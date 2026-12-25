<p align="center"><a href="README.md">English</a> | <b>العربية</b></p>

<p align="center">
  <a href="https://re-arrange.pixlorm-des.com/"><img src="docs/banner-ar.png" alt="RE Arrange: اعرف ما في المجلد قبل أن تفتحه" width="100%"></a>
</p>

<div dir="rtl">

<h3 align="center">
  <a href="https://re-arrange.pixlorm-des.com/">موقع الأداة</a> &nbsp;·&nbsp;
  <a href="https://re-arrange.pixlorm-des.com/#systems">التنزيل</a>
</h3>

أداة RE Arrange تعرض لك ما في المجلد **قبل أن تفتحه**. ترى عدد الملفات بجانب كل مجلد، وبنقرة واحدة تعرف أنواعها وأحجامها وأسماءها. الأداة مكتوبة بلغة Rust، وهي تقرأ ملفاتك فقط.

## التنزيل

| النظام | الملف | جُرّبت على |
| --- | --- | --- |
| **Windows 10 وWindows 11** | [RE-Arrange.exe](https://re-arrange.pixlorm-des.com/RE-Arrange.exe): ملف واحد حجمه 5 MB، دون تنصيب | Windows 11 |
| **macOS** (Apple silicon وIntel) | [RE-Arrange.dmg](https://re-arrange.pixlorm-des.com/RE-Arrange.dmg) | macOS 26 |
| **Ubuntu وDebian وLinux Mint** | [RE-Arrange.deb](https://re-arrange.pixlorm-des.com/RE-Arrange.deb) | Ubuntu 22.04 |
| **أنظمة Linux الأخرى** | [RE-Arrange-linux.tar.gz](https://re-arrange.pixlorm-des.com/RE-Arrange-linux.tar.gz) | |

الأرقام على المجلدات متاحة حاليًا **على Windows فقط**. وفي macOS وLinux تعمل نافذة البرنامج وخيار الزر الأيمن.

<details>
<summary><b>هل حذّرك النظام في أول مرة؟</b></summary>

البرنامج جديد، وليس له توقيع رقمي مدفوع حتى الآن.

- **في Windows:** اختر **More info** ثم **Run anyway**.
- **في macOS:** انقل البرنامج إلى Applications ثم افتحه. وإذا منعه النظام فافتح **System Settings** ثم **Privacy & Security** واختر **Open Anyway**.

يمكنك قبل فتح ملف Windows أن [تتأكد من بصمته SHA-256](https://re-arrange.pixlorm-des.com/RE-Arrange.exe.sha256).

</details>

## نقرة واحدة تكشف المجلد

كل بتلة نوع من الملفات، وعدد بتلاته بقدر حصته من المجلد. وكل شعاع حولها ملف، وكلما طال الشعاع كان الملف أثقل.

<table>
  <tr>
    <td width="33%" valign="top"><img src="site/pics/panel-ar-4.webp" alt="مجلد فيه 41 ملفًا: فيديو وصوت"></td>
    <td width="33%" valign="top"><img src="site/pics/panel-ar-1.webp" alt="مجلد فيه 180 صورة"></td>
    <td width="33%" valign="top"><img src="site/pics/panel-ar-3.webp" alt="مجلد فيه 70 مستندًا"></td>
  </tr>
</table>

## أين ذهبت مساحة جهازك؟

تقسم النافذة المجلد إلى جمرات، وتجمعها أكوامًا حسب آخر تعديل لكل ملف. الجمر المتوهج ملفات جديدة، والرماد ملفات لم يغيّرها أحد منذ مدة طويلة. انقر أي كومة لترى ما فيها.

![نافذة RE Arrange](site/pics/window-ar-3.webp)

## ثلاث علامات تستحق انتباهك

<table>
  <tr>
    <th width="33%">جديد منذ آخر زيارة</th>
    <th width="33%">برنامج متنكّر</th>
    <th width="33%">في السحابة فقط</th>
  </tr>
  <tr>
    <td valign="top">الملفات التي وصلت بعد آخر مرة فتحت فيها المجلد.</td>
    <td valign="top">برنامج اسمه يشبه اسم صورة أو مستند، مثل <code dir="ltr">photo.jpg.exe</code>. تقرأ الأداة الاسم فقط، ولا تغني عن برنامج الحماية.</td>
    <td valign="top">ملفات لا تفتح إلا بالإنترنت: كم عددها وكم حجمها.</td>
  </tr>
  <tr>
    <td valign="top"><img src="site/pics/sign-ar-new.webp" alt="علامة الملفات الجديدة"></td>
    <td valign="top"><img src="site/pics/sign-ar-poses.webp" alt="علامة البرنامج المتنكّر"></td>
    <td valign="top"><img src="site/pics/sign-ar-away.webp" alt="علامة ملفات السحابة"></td>
  </tr>
</table>

## خفيفة وآمنة

- **سريعة:** عدّت 842,000 ملف في ثانيتين على جهازنا. وتختلف السرعة من جهاز إلى آخر.
- **ملفاتك آمنة:** لا تعدّلها ولا تنقلها ولا تغيّر أسماءها ولا تحذفها، ولا تنزّل الملفات المحفوظة في السحابة.
- **تحفظ خصوصيتك:** لا ترسل شيئًا عنك ولا عن ملفاتك. تتصل بالإنترنت لتبحث عن إصدار جديد فقط، ويمكنك إيقاف ذلك.
- **تحدّث نفسها** على الأنظمة الثلاثة: تتأكد من التوقيع أولًا، وإذا لم يعمل الإصدار الجديد عادت إلى السابق.
- **لا تغيّر أي برنامج آخر:** الأرقام مرسومة على طبقة شفافة فوق File Explorer.

## البناء من الكود

<div dir="ltr">

```
cargo build --release -p re-arrange
cargo test
```

</div>

ترتيب المشروع وطريقة إصدار نسخة جديدة مكتوبان بالإنجليزية في [BUILDING.md](BUILDING.md).

## المساعدة والدعم

[أبلغ عن مشكلة](https://github.com/saudsdesigner/re-arrange/issues) · [ادعم الأداة على Ko-fi](https://ko-fi.com/saudsdesigner) · [أعمالنا في Pixlorm](https://pixlorm-des.com/repo/sauds_designer)

الخط IBM Plex Sans Arabic، والأيقونات من Lucide، ورخصهما في [`app/assets`](app/assets). ورخص المكتبات [في الموقع](https://re-arrange.pixlorm-des.com/licences.txt).

</div>
