<p align="center"><b>English</b> | <a href="README.ar.md">العربية</a></p>

<p align="center">
  <a href="https://re-arrange.pixlorm-des.com/en/"><img src="docs/banner.png" alt="RE Arrange: know what is in a folder before you open it" width="100%"></a>
</p>

<h3 align="center">
  <a href="https://re-arrange.pixlorm-des.com/en/">Website</a> &nbsp;·&nbsp;
  <a href="#download">Download</a>
</h3>

RE Arrange shows you what is inside a folder **before you open it**. See the number of files beside every folder; one click shows their kinds, sizes and names. It is written in Rust, and it only reads your files.

## Download

| System | File | Tested on |
| --- | --- | --- |
| **Windows 10 and 11** | [RE-Arrange.exe](https://re-arrange.pixlorm-des.com/RE-Arrange.exe) · one 5 MB file, nothing to install | Windows 11 |
| **macOS** (Apple silicon and Intel) | [RE-Arrange.dmg](https://re-arrange.pixlorm-des.com/RE-Arrange.dmg) | macOS 26 |
| **Ubuntu, Debian, Linux Mint** | [RE-Arrange.deb](https://re-arrange.pixlorm-des.com/RE-Arrange.deb) | Ubuntu 22.04 |
| **Other Linux** | [RE-Arrange-linux.tar.gz](https://re-arrange.pixlorm-des.com/RE-Arrange-linux.tar.gz) | |

The numbers on folders are available on **Windows only** so far. macOS and Linux get the window and the right-click entry.

<details>
<summary><b>Your system warns you the first time?</b></summary>

The program is new and has no paid digital signature yet.

- **Windows:** choose **More info**, then **Run anyway**.
- **macOS:** move it to Applications and open it. If macOS stops it, go to **System Settings → Privacy & Security** and choose **Open Anyway**.

You can [check the Windows file against its SHA-256](https://re-arrange.pixlorm-des.com/RE-Arrange.exe.sha256) before you open it.
</details>

## One click opens the folder

Each petal is a kind of file, sized by its share of the folder. Each ray around it is a file, and the longer the ray, the heavier the file.

<table>
  <tr>
    <td width="33%" valign="top"><img src="site/pics/panel-en-1.webp" alt="A folder of 121 files: images and design files"></td>
    <td width="33%" valign="top"><img src="site/pics/panel-en-0.webp" alt="A folder of 9 files: archives, video and design"></td>
    <td width="33%" valign="top"><img src="site/pics/panel-en-2.webp" alt="A folder of 70 documents"></td>
  </tr>
</table>

## Where did your space go?

The window cuts a folder into coals and heaps them by the last time each file changed. Glowing coals are new files; ash is files nobody has touched for a long time. Click a heap to see what is in it.

![The RE Arrange window](site/pics/window-en-2.webp)

## Three marks that deserve a look

<table>
  <tr>
    <th width="33%">New since your last visit</th>
    <th width="33%">Program in disguise</th>
    <th width="33%">Only in the cloud</th>
  </tr>
  <tr>
    <td valign="top">Files that arrived after you last opened the folder.</td>
    <td valign="top">A program named like a picture or a document, such as <code>photo.jpg.exe</code>. It reads the name only and does not replace your antivirus.</td>
    <td valign="top">Files that need the internet to open: how many, and how large.</td>
  </tr>
  <tr>
    <td valign="top"><img src="site/pics/sign-en-new.webp" alt="The mark for new files"></td>
    <td valign="top"><img src="site/pics/sign-en-poses.webp" alt="The mark for a program in disguise"></td>
    <td valign="top"><img src="site/pics/sign-en-away.webp" alt="The mark for files in the cloud"></td>
  </tr>
</table>

## Light and safe

- **Fast:** it counted 842,000 files in two seconds on our computer. Yours will depend on your computer and disk.
- **Your files are safe:** it never changes, moves, renames or deletes them, and it does not download files kept in the cloud.
- **Private:** it sends nothing about you or your files. It goes online only to look for a new version, and you can turn that off.
- **Updates itself** on all three systems, checks the signature first, and goes back to the previous version if the new one does not work.
- **No other program is changed:** the numbers are drawn on a clear layer above File Explorer.

## Build from source

```
cargo build --release -p re-arrange
cargo test
```

How the project is laid out and how a new version is released: [BUILDING.md](BUILDING.md).

## Help and support

[Report a problem](https://github.com/saudsdesigner/re-arrange/issues) · [Support this tool on Ko-fi](https://ko-fi.com/saudsdesigner) · [More from Pixlorm](https://pixlorm-des.com/repo/sauds_designer)

Font: IBM Plex Sans Arabic. Icons: Lucide. Their licences are in [`app/assets`](app/assets), and those of the libraries are [listed on the website](https://re-arrange.pixlorm-des.com/licences.txt).
