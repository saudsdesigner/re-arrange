<p align="center"><a href="README.md">English</a> | <b>العربية</b></p>

<p align="center">
  <a href="https://re-arrange.pixlorm-des.com/ar/"><img src="docs/banner-ar.png" alt="RE Arrange: اعرف ما في المجلد قبل أن تفتحه" width="100%"></a>
</p>

<div dir="rtl">

<h3 align="center">
  <a href="https://re-arrange.pixlorm-des.com/ar/">موقع الأداة</a> &nbsp;·&nbsp;
  <a href="https://re-arrange.pixlorm-des.com/ar/#systems">التنزيل</a> &nbsp;·&nbsp;
  <a href="https://ko-fi.com/saudsdesigner">ادعم الأداة</a>
</h3>

تُريك أداة RE Arrange ما في المجلد **قبل أن تفتحه**: ترى عدد الملفات بجانب كل مجلد، وبنقرة واحدة تعرف أنواعها وأحجامها وأسماءها. الأداة مكتوبة بلغة Rust، ولا تفعل بملفاتك سوى قراءتها.

<p align="center">
  <img src="docs/demo-ar.webp" alt="عدد بجانب كل مجلد، ثم نقرة تكشف ما فيه" width="100%">
  <br><sub>من شاشة التجربة في <a href="https://re-arrange.pixlorm-des.com/ar/">موقع الأداة</a>.</sub>
</p>

## التنزيل

| النظام | الملف | اختُبر على |
| --- | --- | --- |
| **Windows 10 وWindows 11** | [RE-Arrange.exe](https://re-arrange.pixlorm-des.com/RE-Arrange.exe): ملف واحد بحجم 5 MB لا يحتاج إلى تنصيب | Windows 11 |
| **macOS** (Apple silicon وIntel) | [RE-Arrange.dmg](https://re-arrange.pixlorm-des.com/RE-Arrange.dmg) | macOS 26 |
| **Ubuntu وDebian وLinux Mint** | [RE-Arrange.deb](https://re-arrange.pixlorm-des.com/RE-Arrange.deb) | Ubuntu 22.04 |
| **أنظمة Linux الأخرى** | [RE-Arrange-linux.tar.gz](https://re-arrange.pixlorm-des.com/RE-Arrange-linux.tar.gz) | |

الأرقام على المجلدات متاحة حاليًا **على Windows فقط**. أما في macOS وLinux فتتوفر نافذة البرنامج وخيار في قائمة الزر الأيمن.

<details>
<summary><b>هل ظهر لك تحذير عند أول تشغيل؟</b></summary>

البرنامج جديد، ولا يحمل حتى الآن توقيعًا رقميًا مدفوعًا.

- **في Windows:** اختر **More info** ثم **Run anyway**.
- **في macOS:** انقل البرنامج إلى مجلد Applications ثم افتحه. وإذا منعه النظام فانتقل إلى **System Settings** ثم **Privacy & Security** واختر **Open Anyway**.

ويمكنك قبل فتح ملف Windows [التحقق من بصمته SHA-256](https://re-arrange.pixlorm-des.com/RE-Arrange.exe.sha256).

</details>

## نقرة واحدة تكشف المجلد

تظهر هالة من الجمر حول عدد الملفات. لكل نوع من الملفات لونه، وقوس طوله بقدر نسبته من عدد الملفات. ومرّر المؤشر حول الهالة لترى كل ملف في وسطها.

<table>
  <tr>
    <td width="33%" valign="top"><img src="site/pics/panel-ar-4.webp" alt="مجلد فيه 41 ملفًا: فيديو وصوت"></td>
    <td width="33%" valign="top"><img src="site/pics/panel-ar-1.webp" alt="مجلد فيه 180 صورة"></td>
    <td width="33%" valign="top"><img src="site/pics/panel-ar-3.webp" alt="مجلد فيه 70 مستندًا"></td>
  </tr>
</table>

## أين ذهبت مساحة جهازك؟

تعرض نافذة البرنامج المجلد على هيئة حلقة من الجمر: لكل نوع من الملفات قوس بقدر ما يشغل من المساحة، وعدد الملفات في الوسط. انقر قوسًا لترى أكبر ملفاته، أو اختر عمرًا من تحت الحلقة لترى ما لم يتغير منذ مدة طويلة. وفي أعلى النافذة أيقونة لكل مكان ولكل قرص، وحلقة تبيّن امتلاء القرص، وزرّا الرجوع والتقدّم.

![نافذة RE Arrange](site/pics/window-ar-5.webp)

## ثلاث علامات تستحق انتباهك

<table>
  <tr>
    <th width="33%">جديد منذ آخر زيارة</th>
    <th width="33%">برنامج متنكّر</th>
    <th width="33%">في السحابة فقط</th>
  </tr>
  <tr>
    <td valign="top">الملفات التي وصلت بعد آخر مرة فتحت فيها المجلد.</td>
    <td valign="top">برنامج يوحي اسمه بأنه صورة أو مستند، مثل <code dir="ltr">photo.jpg.exe</code>. تعتمد الأداة على الاسم وحده، ولا تُغني عن برنامج الحماية.</td>
    <td valign="top">ملفات لا تُفتح دون اتصال بالإنترنت، مع بيان عددها وحجمها.</td>
  </tr>
</table>

<p align="center">
  <img src="docs/signs-ar.webp" alt="العلامات الثلاث، وكل علامة تفتح ملفاتها" width="100%">
</p>

## سريعة وآمنة

- **سريعة:** أحصت 842,000 ملف في ثانيتين على جهازنا، وتختلف السرعة من جهاز إلى آخر.
- **جاهزة للمجلدات الضخمة:** تعرض العدد ولو بلغ مليار ملف أو أكثر، مختصرًا وواضحًا.
- **ملفاتك آمنة:** لا تعدّلها ولا تنقلها ولا تغيّر أسماءها ولا تحذفها، ولا تنزّل الملفات المحفوظة في السحابة.
- **تحترم خصوصيتك:** لا ترسل أي معلومات عنك أو عن ملفاتك، ولا تتصل بالإنترنت إلا للبحث عن إصدار جديد، ويمكنك إيقاف ذلك.
- **تحدّث نفسها** على الأنظمة الثلاثة بعد التحقق من التوقيع، وإذا لم يعمل الإصدار الجديد عادت إلى السابق.
- **لا تغيّر أي برنامج آخر:** الأرقام مرسومة على طبقة شفافة فوق File Explorer.

## البناء من الشيفرة المصدرية

<div dir="ltr">

```
cargo build --release -p re-arrange
cargo test
```

</div>

تجد شرح بنية المشروع وخطوات إصدار نسخة جديدة في [BUILDING.md](BUILDING.md) (بالإنجليزية).

## ادعم الأداة

<p align="center">هل أفادك البرنامج؟ يمكنك دعم تطويره بأي مبلغ تختاره.</p>

<p align="center">
  <a href="https://ko-fi.com/saudsdesigner"><img src="docs/support-ar.png" alt="ادعم الأداة على Ko-fi" height="52"></a>
</p>

## المساعدة

[أبلغ عن مشكلة](https://github.com/saudsdesigner/re-arrange/issues) · [المزيد من Pixlorm](https://pixlorm-des.com/repo/sauds_designer)

## الرخصة

الشيفرة المصدرية برخصة [MIT](LICENSE). أما اسم RE Arrange وشعارها، وشعارا SAUD DESIGNER وPixlorm، [فليست ضمنها](brand/README.md).

الخط IBM Plex Sans Arabic، والأيقونات من Lucide، ورخصتاهما في [`app/assets`](app/assets). ورخص المكتبات [في الموقع](https://re-arrange.pixlorm-des.com/licences.txt).

</div>
