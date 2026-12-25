//! Maps a file extension to one of nine kinds.

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Image,
    Video,
    Audio,
    Design,
    Document,
    Code,
    Archive,
    Program,
    Other,
}

pub const KINDS: [Kind; 9] = [
    Kind::Image,
    Kind::Video,
    Kind::Audio,
    Kind::Design,
    Kind::Document,
    Kind::Code,
    Kind::Archive,
    Kind::Program,
    Kind::Other,
];

/// `ext` must be lowercase and without the dot.
pub fn kind_of(ext: &str) -> Kind {
    match ext {
        "jpg" | "jpeg" | "jpe" | "jfif" | "png" | "gif" | "webp" | "bmp" | "tif" | "tiff"
        | "svg" | "ico" | "icns" | "heic" | "heif" | "avif" | "jxl" | "raw" | "cr2" | "cr3"
        | "nef" | "arw" | "dng" | "orf" | "rw2" | "raf" | "tga" | "exr" | "hdr" | "dds" => {
            Kind::Image
        }
        "mp4" | "mov" | "mkv" | "avi" | "webm" | "wmv" | "flv" | "m4v" | "mpg" | "mpeg"
        | "3gp" | "mts" | "m2ts" | "mxf" | "ogv" | "vob" | "braw" | "r3d" => Kind::Video,
        "mp3" | "wav" | "flac" | "aac" | "ogg" | "m4a" | "wma" | "aif" | "aiff" | "opus"
        | "mid" | "midi" | "amr" => Kind::Audio,
        "psd" | "psb" | "ai" | "eps" | "indd" | "idml" | "indt" | "xd" | "fig" | "sketch"
        | "afdesign" | "afphoto" | "afpub" | "cdr" | "kra" | "xcf" | "procreate" | "pen"
        | "aep" | "aepx" | "aet" | "prproj" | "mogrt" | "drp" | "drt" | "fcpxml" | "veg"
        | "blend" | "c4d" | "max" | "ma" | "mb" | "fbx" | "obj" | "gltf" | "glb" | "usdz"
        | "stl" | "3mf" | "step" | "stp" | "dwg" | "dxf" | "skp" | "ase" | "aco" | "abr"
        | "cube" | "lottie" | "riv" | "ttf" | "otf" | "woff" | "woff2" | "ttc" | "eot" | "fon"
        | "pfb" => Kind::Design,
        "pdf" | "doc" | "docx" | "dotx" | "rtf" | "odt" | "txt" | "md" | "pages" | "xls"
        | "xlsx" | "xlsm" | "ods" | "csv" | "tsv" | "numbers" | "ppt" | "pptx" | "pps"
        | "ppsx" | "potx" | "odp" | "key" | "epub" | "mobi" | "tex" | "log" | "srt" | "vtt"
        | "ass" | "one" | "eml" | "msg" => Kind::Document,
        "js" | "mjs" | "cjs" | "jsx" | "tsx" | "html" | "htm" | "css" | "scss" | "sass"
        | "less" | "vue" | "svelte" | "astro" | "py" | "pyi" | "ipynb" | "rs" | "go" | "c"
        | "h" | "cc" | "cpp" | "cxx" | "hpp" | "cs" | "java" | "kt" | "kts" | "swift" | "m"
        | "mm" | "dart" | "php" | "rb" | "lua" | "pl" | "r" | "jl" | "scala" | "ex" | "exs"
        | "sh" | "bash" | "zsh" | "ps1" | "psm1" | "bat" | "cmd" | "sql" | "json" | "jsonc"
        | "json5" | "yaml" | "yml" | "toml" | "xml" | "ini" | "cfg" | "conf" | "map" | "wasm"
        | "glsl" | "hlsl" | "wgsl" | "jsxbin" | "graphql" | "proto" | "gradle" | "cmake"
        // `.ts` is far more often TypeScript than an MPEG transport stream.
        | "ts" => Kind::Code,
        "zip" | "rar" | "7z" | "tar" | "gz" | "tgz" | "bz2" | "xz" | "zst" | "lz4" | "cab"
        | "iso" | "img" | "vhd" | "vhdx" | "jar" | "war" => Kind::Archive,
        "exe" | "msi" | "msix" | "appx" | "dll" | "sys" | "com" | "scr" | "ocx" | "dmg"
        | "pkg" | "dylib" | "so" | "deb" | "rpm" | "appimage" | "flatpak" | "snap" | "apk"
        | "aab" | "ipa" | "lnk" | "desktop" | "aex" | "plugin" => Kind::Program,
        _ => Kind::Other,
    }
}
