//! Sees what a file manager is showing: which folder, which rows, and where.
//!
//! Everything comes through UI Automation, the interface Windows offers to
//! screen readers. Nothing is loaded into the file manager and nothing in it changes.

use crate::draw::{rect, Rect};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use windows::{
    core::{Interface, BSTR, PWSTR},
    Win32::{
        Foundation::{CloseHandle, HWND, RECT},
        Graphics::Gdi::{GetDC, GetPixel, ReleaseDC},
        System::{
            Com::{CoCreateInstance, CoTaskMemFree, IServiceProvider, CLSCTX_ALL, CLSCTX_INPROC_SERVER},
            Threading::{
                OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT, PROCESS_QUERY_LIMITED_INFORMATION,
            },
            Variant::VARIANT,
        },
        UI::{
            Accessibility::*,
            Shell::{
                IFolderView, IPersistFolder2, IShellBrowser, IShellWindows, IWebBrowser2, SHGetPathFromIDListEx,
                SID_STopLevelBrowser, ShellWindows, GPFIDL_DEFAULT,
            },
            WindowsAndMessaging::{
                GetClassNameW, GetForegroundWindow, GetWindowLongPtrW, GetWindowThreadProcessId, GWL_EXSTYLE,
                GWL_STYLE, WS_EX_LAYOUTRTL, WS_THICKFRAME,
            },
        },
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Host {
    Explorer,
    Rustyfiles,
}

impl Host {
    /// Where names start in a row, and the size of their letters.
    pub fn names(self) -> (f32, f32) {
        match self {
            Host::Explorer => (24.0, 12.0),
            Host::Rustyfiles => (36.0, 14.0),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub name: String,
    pub path: PathBuf,
    pub at: Rect,
    pub selected: bool,
}

/// The column the names stand in, where the file manager says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub left: f32,
    pub right: f32,
    /// The window reads from the right, as Windows does in Arabic.
    pub mirrored: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub window: isize,
    pub path: PathBuf,
    /// The part of the window the rows scroll in.
    pub list: Rect,
    /// Folders only.
    pub rows: Vec<Row>,
    pub host: Host,
    /// Whether its rows are light on dark, when that could be seen.
    pub dark: Option<bool>,
    /// Only in Explorer's details, which has other columns beside the names.
    pub names: Option<Span>,
}

/// Which file manager a window belongs to, if any. Its menus and dialogs do not count.
pub fn host(window: HWND) -> Option<Host> {
    let style = unsafe { GetWindowLongPtrW(window, GWL_STYLE) } as u32;
    if style & WS_THICKFRAME.0 == 0 {
        return None;
    }
    let mut class = [0u16; 64];
    let len = unsafe { GetClassNameW(window, &mut class) } as usize;
    match String::from_utf16_lossy(&class[..len]).as_str() {
        "CabinetWClass" => Some(Host::Explorer),
        // The class belongs to a toolkit other programs use too, so ask whose window it is.
        "GPUI::Window" if program(window)?.eq_ignore_ascii_case("rustyfiles.exe") => Some(Host::Rustyfiles),
        _ => None,
    }
}

fn program(window: HWND) -> Option<String> {
    unsafe {
        let mut id = 0;
        GetWindowThreadProcessId(window, Some(&mut id));
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
        let mut path = [0u16; 1024];
        let mut len = path.len() as u32;
        let done = QueryFullProcessImageNameW(process, PROCESS_NAME_FORMAT(0), PWSTR(path.as_mut_ptr()), &mut len);
        let _ = CloseHandle(process);
        done.ok()?;
        let path = String::from_utf16_lossy(&path[..len as usize]);
        Some(path.rsplit('\\').next()?.to_string())
    }
}

/// The file manager was too busy to answer. That says nothing about what it shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unread;

pub struct Eyes {
    uia: IUIAutomation,
    cache: IUIAutomationCacheRequest,
    is_item: IUIAutomationCondition,
    is_list: IUIAutomationCondition,
    is_items_view: IUIAutomationCondition,
    is_group: IUIAutomationCondition,
    is_link: IUIAutomationCondition,
    is_header: IUIAutomationCondition,
    is_name_column: IUIAutomationCondition,
    found: Option<Found>,
}

/// What stays the same while one folder is open.
struct Found {
    window: isize,
    list: IUIAutomationElement,
    address: Option<IUIAutomationElement>,
    path: PathBuf,
    folders: HashSet<String>,
    read: Instant,
    dark: Option<bool>,
    judged: Option<Instant>,
    /// The heading of the column of names, and when it was last looked for.
    column: Option<IUIAutomationElement>,
    sought: Option<Instant>,
}

impl Eyes {
    /// COM must already be started on this thread.
    pub fn new() -> windows::core::Result<Self> {
        unsafe {
            let uia: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
            let cache = uia.CreateCacheRequest()?;
            for property in [
                UIA_NamePropertyId,
                UIA_BoundingRectanglePropertyId,
                UIA_SelectionItemIsSelectedPropertyId,
            ] {
                cache.AddProperty(property)?;
            }
            let is = |property, value: VARIANT| uia.CreatePropertyCondition(property, &value);
            let kind = |id: UIA_CONTROLTYPE_ID| is(UIA_ControlTypePropertyId, VARIANT::from(id.0));
            Ok(Eyes {
                is_item: kind(UIA_ListItemControlTypeId)?,
                // The sidebar is a list too, but only the files can be selected as a set.
                is_list: uia.CreateAndCondition(
                    &kind(UIA_ListControlTypeId)?,
                    &is(UIA_IsSelectionPatternAvailablePropertyId, VARIANT::from(true))?,
                )?,
                is_items_view: is(UIA_ClassNamePropertyId, VARIANT::from(BSTR::from("UIItemsView")))?,
                is_group: kind(UIA_GroupControlTypeId)?,
                is_link: uia.CreateAndCondition(
                    &kind(UIA_ButtonControlTypeId)?,
                    &is(UIA_IsInvokePatternAvailablePropertyId, VARIANT::from(true))?,
                )?,
                is_header: is(UIA_ClassNamePropertyId, VARIANT::from(BSTR::from("UIViewHeader")))?,
                is_name_column: is(
                    UIA_AutomationIdPropertyId,
                    VARIANT::from(BSTR::from("System.ItemNameDisplay")),
                )?,
                cache,
                uia,
                found: None,
            })
        }
    }

    /// `None` when it shows something that is not a folder.
    pub fn look(&mut self, window: HWND, host: Host) -> Result<Option<View>, Unread> {
        if let Some(view) = self.read(window, host) {
            return Ok(view);
        }
        // The list may have been rebuilt; find it again once.
        let known = self.found.take();
        let view = self.read(window, host);
        if view.is_none() {
            self.found = known;
        }
        view.ok_or(Unread)
    }

    /// Nothing at all when a part of it could not be read.
    fn read(&mut self, window: HWND, host: Host) -> Option<Option<View>> {
        unsafe {
            if self.found.as_ref().is_none_or(|f| f.window != window.0 as isize) {
                let root = self.uia.ElementFromHandle(window).ok()?;
                let (list, address) = match host {
                    Host::Explorer => (root.FindFirst(TreeScope_Descendants, &self.is_items_view).ok()?, None),
                    Host::Rustyfiles => (
                        root.FindFirst(TreeScope_Descendants, &self.is_list).ok()?,
                        Some(root.FindFirst(TreeScope_Children, &self.is_group).ok()?),
                    ),
                };
                self.found = Some(Found {
                    window: window.0 as isize,
                    list,
                    address,
                    path: PathBuf::new(),
                    folders: HashSet::new(),
                    read: Instant::now(),
                    dark: None,
                    judged: None,
                    column: None,
                    sought: None,
                });
            }
            let found = self.found.as_ref()?;
            let paths = match &found.address {
                Some(address) => vec![self.breadcrumbs(address)?],
                None => explorer_paths(window),
            };
            let area = found.list.CurrentBoundingRectangle().ok()?;
            let items = found
                .list
                .FindAllBuildCache(TreeScope_Children, &self.is_item, &self.cache)
                .ok()?;
            let count = items.Length().ok()?;
            let mut seen = Vec::with_capacity(count as usize);
            for i in 0..count.min(3000) {
                let item = items.GetElement(i).ok()?;
                let at = item.CachedBoundingRectangle().ok()?;
                if at.bottom <= area.top || at.top >= area.bottom || at.right <= at.left {
                    continue;
                }
                let selected = item
                    .GetCachedPropertyValue(UIA_SelectionItemIsSelectedPropertyId)
                    .is_ok_and(|v| bool::try_from(&v).unwrap_or(false));
                seen.push((
                    clean(&String::from_utf16_lossy(&item.CachedName().ok()?)),
                    screen(at),
                    selected,
                ));
            }

            let found = self.found.as_mut()?;
            // Explorer names every tab's folder but not which tab is in front. The rows tell.
            let path = match paths.len() {
                // In the middle of a click Explorer does not always say. The rows still do.
                0 if fits(&found.folders, &seen) => found.path.clone(),
                0 => return Some(None),
                1 => paths.into_iter().next()?,
                _ if paths.contains(&found.path) && fits(&found.folders, &seen) => found.path.clone(),
                _ => paths.into_iter().max_by_key(|p| {
                    let names = folders(p);
                    seen.iter().filter(|row| names.contains(&row.0)).count()
                })?,
            };
            if found.path != path {
                found.folders = folders(&path);
                found.read = Instant::now();
                found.path = path;
            } else if found.read.elapsed() > Duration::from_millis(1500) {
                found.folders = folders(&found.path);
                found.read = Instant::now();
            }
            if found.judged.is_none_or(|at| at.elapsed() > Duration::from_secs(5)) {
                if let Some(dark) = is_dark(window, area) {
                    (found.dark, found.judged) = (Some(dark), Some(Instant::now()));
                }
            }
            let names = (host == Host::Explorer).then(|| self.names(window)).flatten();
            let found = self.found.as_mut()?;
            let rows = seen
                .into_iter()
                .filter(|(name, ..)| found.folders.contains(name))
                .map(|(name, at, selected)| Row {
                    path: found.path.join(&name),
                    name,
                    at,
                    selected,
                })
                .collect();
            Some(Some(View {
                window: found.window,
                path: found.path.clone(),
                list: screen(area),
                rows,
                host,
                dark: found.dark,
                names,
            }))
        }
    }

    /// Where the column of names lies now. Icons and lists have no columns.
    unsafe fn names(&mut self, window: HWND) -> Option<Span> {
        let found = self.found.as_mut()?;
        let due = found.sought.is_none_or(|at| at.elapsed() > Duration::from_millis(1500));
        if found.column.is_none() && due {
            found.sought = Some(Instant::now());
            found.column = found
                .list
                .FindFirst(TreeScope_Children, &self.is_header)
                .and_then(|header| header.FindFirst(TreeScope_Children, &self.is_name_column))
                .ok();
        }
        let at = found.column.as_ref()?.CurrentBoundingRectangle();
        match at {
            Ok(at) if at.right > at.left => Some(Span {
                left: at.left as f32,
                right: at.right as f32,
                mirrored: GetWindowLongPtrW(window, GWL_EXSTYLE) as u32 & WS_EX_LAYOUTRTL.0 != 0,
            }),
            // The view has changed; it is looked for again shortly.
            _ => {
                found.column = None;
                None
            }
        }
    }

    /// rustyfiles shows the path as buttons: C:, Users, and so on.
    unsafe fn breadcrumbs(&self, address: &IUIAutomationElement) -> Option<PathBuf> {
        let parts = address
            .FindAllBuildCache(TreeScope_Children, &self.is_link, &self.cache)
            .ok()?;
        let mut path: Option<PathBuf> = None;
        for i in 0..parts.Length().ok()? {
            let name = clean(&String::from_utf16_lossy(&parts.GetElement(i).ok()?.CachedName().ok()?));
            match (&mut path, drive(&name)) {
                (None, Some(root)) => path = Some(root),
                (Some(path), _) => path.push(name),
                (None, None) => {}
            }
        }
        path
    }
}

/// Looks at a few points of the empty edge beside the rows.
fn is_dark(window: HWND, list: RECT) -> Option<bool> {
    unsafe {
        // Something else may be lying over it otherwise.
        if GetForegroundWindow() != window {
            return None;
        }
        let screen = GetDC(None);
        let h = list.bottom - list.top;
        let mut light = 0;
        for y in [list.top + h / 8, list.top + h / 2, list.bottom - h / 8] {
            let c = GetPixel(screen, list.left + 3, y).0;
            if c == u32::MAX {
                ReleaseDC(None, screen);
                return None;
            }
            let (r, g, b) = (c & 255, c >> 8 & 255, c >> 16 & 255);
            light += u32::from(r * 3 + g * 6 + b > 1280);
        }
        ReleaseDC(None, screen);
        Some(light < 2)
    }
}

/// "C:" and "Des (E:)" are both the root of a drive.
fn drive(name: &str) -> Option<PathBuf> {
    let name = name.trim_end_matches([')', '\\']);
    let letter = name.strip_suffix(':')?.chars().next_back()?;
    letter
        .is_ascii_alphabetic()
        .then(|| PathBuf::from(format!("{letter}:\\")))
}

/// Names can carry invisible marks that keep Arabic and Latin in order on screen.
fn clean(name: &str) -> String {
    name.chars()
        .filter(|c| !matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
        .collect()
}

fn folders(path: &Path) -> HashSet<String> {
    let Ok(dir) = std::fs::read_dir(path) else {
        return HashSet::new();
    };
    dir.flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| clean(&e.file_name().to_string_lossy()))
        .collect()
}

fn screen(r: RECT) -> Rect {
    rect(
        r.left as f32,
        r.top as f32,
        (r.right - r.left) as f32,
        (r.bottom - r.top) as f32,
    )
}

/// Every row that is a folder here is one there as well.
fn fits(folders: &HashSet<String>, seen: &[(String, Rect, bool)]) -> bool {
    let known = seen.iter().filter(|row| folders.contains(&row.0)).count();
    known > 0 && known * 2 >= folders.len().min(seen.len())
}

/// The folders open in this window, one for each tab.
pub fn explorer_paths(window: HWND) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    unsafe {
        let Ok(windows) = CoCreateInstance::<_, IShellWindows>(&ShellWindows, None, CLSCTX_ALL) else {
            return paths;
        };
        for i in 0..windows.Count().unwrap_or(0) {
            let path = (|| {
                let item = windows.Item(&VARIANT::from(i)).ok()?;
                let browser: IWebBrowser2 = item.cast().ok()?;
                if browser.HWND().ok()?.0 != window.0 as isize {
                    return None;
                }
                let services: IServiceProvider = item.cast().ok()?;
                let browser: IShellBrowser = services.QueryService(&SID_STopLevelBrowser).ok()?;
                let view: IFolderView = browser.QueryActiveShellView().ok()?.cast().ok()?;
                let folder: IPersistFolder2 = view.GetFolder().ok()?;
                let id = folder.GetCurFolder().ok()?;
                let mut path = [0u16; 2048];
                let ok = SHGetPathFromIDListEx(id, &mut path, GPFIDL_DEFAULT).as_bool();
                CoTaskMemFree(Some(id as *const _));
                let len = path.iter().position(|c| *c == 0)?;
                (ok && len > 0).then(|| PathBuf::from(String::from_utf16_lossy(&path[..len])))
            })();
            paths.extend(path);
        }
    }
    paths
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_drives() {
        assert_eq!(clean("\u{2067}صور المنتجات\u{2069}"), "صور المنتجات");
        assert_eq!(drive("C:"), Some("C:\\".into()));
        assert_eq!(drive("Des (E:)"), Some("E:\\".into()));
        assert_eq!(drive("Users"), None);
        assert_eq!(drive("Home"), None);
    }
}
