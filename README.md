<p align="center"><b>English</b> | <a href="README.ar.md">العربية</a></p>

<p align="center">
  <a href="https://re-arrange.pixlorm-des.com/"><img src="docs/banner.png" alt="RE Arrange: know what is in a folder before you open it" width="100%"></a>
</p>

<h3 align="center">
  <a href="https://re-arrange.pixlorm-des.com/">Website</a> &nbsp;·&nbsp;
  <a href="#download">Download</a> &nbsp;·&nbsp;
  <a href="https://ko-fi.com/saudsdesigner">Support</a>
</h3>

RE Arrange shows you what is in a folder **before you open it**: see the number of files beside every folder, and with one click learn their kinds, sizes and names. It is written in Rust, and it does nothing to your files but read them.

<p align="center">
  <img src="docs/demo-en.webp" alt="Numbers beside every folder, then a click opens what is inside" width="100%">
  <br><sub>From the try-it screen on the <a href="https://re-arrange.pixlorm-des.com/">website</a>.</sub>
</p>

## Download

| System | File | Tested on |
| --- | --- | --- |
| **Windows 10 and 11** | [RE-Arrange.exe](https://re-arrange.pixlorm-des.com/RE-Arrange.exe) · a single 5 MB file, nothing to install | Windows 11 |
| **macOS** (Apple silicon and Intel) | [RE-Arrange.dmg](https://re-arrange.pixlorm-des.com/RE-Arrange.dmg) | macOS 26 |
| **Ubuntu, Debian, Linux Mint** | [RE-Arrange.deb](https://re-arrange.pixlorm-des.com/RE-Arrange.deb) | Ubuntu 22.04 |
| **Other Linux** | [RE-Arrange-linux.tar.gz](https://re-arrange.pixlorm-des.com/RE-Arrange-linux.tar.gz) | |

The numbers on folders are available on **Windows only** so far. On macOS and Linux you get the program window and an entry in the right-click menu.

<details>
<summary><b>Seeing a warning on first launch?</b></summary>

The program is new and does not carry a paid digital signature yet.

- **Windows:** choose **More info**, then **Run anyway**.
- **macOS:** move it to the Applications folder and open it. If macOS blocks it, go to **System Settings → Privacy & Security** and choose **Open Anyway**.

Before opening the Windows file, you can [verify its SHA-256 checksum](https://re-arrange.pixlorm-des.com/RE-Arrange.exe.sha256).
</details>

## One click opens the folder

A halo of embers opens around the number of files. Each kind of file has its own colour, and an arc as long as its share of the files. Move the pointer around the halo to see each file in the middle.

<table>
  <tr>
    <td width="33%" valign="top"><img src="site/pics/panel-en-1.webp" alt="A folder of 121 files: images and design files"></td>
    <td width="33%" valign="top"><img src="site/pics/panel-en-0.webp" alt="A folder of 9 files: archives, video and design"></td>
    <td width="33%" valign="top"><img src="site/pics/panel-en-2.webp" alt="A folder of 70 documents"></td>
  </tr>
</table>

## Where did your space go?

The program window shows a folder as a ring of embers: every kind of file has an arc as long as the space it takes, with the number of files in the middle. Click an arc to see its largest files, or pick an age under the ring to see what has not changed for a long time. Along the top there is an icon for every place and drive, a ring that shows how full each drive is, and buttons to go back and forward.

![The RE Arrange window](site/pics/window-en-0.webp)

## Three marks that deserve a look

<table>
  <tr>
    <th width="33%">New since your last visit</th>
    <th width="33%">Program in disguise</th>
    <th width="33%">Only in the cloud</th>
  </tr>
  <tr>
    <td valign="top">Files that arrived after you last opened the folder.</td>
    <td valign="top">A program whose name makes it look like a picture or a document, such as <code>photo.jpg.exe</code>. The check relies on the name alone and does not replace your antivirus.</td>
    <td valign="top">Files that cannot be opened without an internet connection, with their number and size.</td>
  </tr>
</table>

<p align="center">
  <img src="docs/signs-en.webp" alt="The three marks, each opening its own files" width="100%">
</p>

## Fast and safe

- **Fast:** it counted 842,000 files in two seconds on our computer. Speed differs from one computer to another.
- **Ready for huge folders:** it shows counts up to a billion files and beyond, shortened to fit (1B).
- **Your files are safe:** it never changes, moves, renames or deletes them, and never downloads files kept in the cloud.
- **Private:** it sends no information about you or your files. It goes online only to look for a new version, and you can turn that off.
- **Updates itself** on all three systems after checking the signature, and goes back to the previous version if the new one does not work.
- **No other program is changed:** the numbers are drawn on a transparent layer above File Explorer.

## Build from source

```
cargo build --release -p re-arrange
cargo test
```

For how the project is laid out and how a new version is released, see [BUILDING.md](BUILDING.md).

## Support this tool

<p align="center">Is the program useful to you? You can support its development with any amount you like.</p>

<p align="center">
  <a href="https://ko-fi.com/saudsdesigner"><img src="docs/support.png" alt="Support this tool on Ko-fi" height="52"></a>
</p>

## Help

[Report a problem](https://github.com/saudsdesigner/re-arrange/issues) · [More from Pixlorm](https://pixlorm-des.com/repo/sauds_designer)

## Licence

The code is under the [MIT licence](LICENSE). The RE Arrange name and logo, and the SAUD DESIGNER and Pixlorm marks, are [not part of it](brand/README.md).

Font: IBM Plex Sans Arabic. Icons: Lucide. Their licences are in [`app/assets`](app/assets), and those of the libraries are [listed on the website](https://re-arrange.pixlorm-des.com/licences.txt).
