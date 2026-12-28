# Writes site/index.html (English, the front page) and site/ar/index.html. Run from here: python page.py
import html, math, os
C=dict(image='#ff8f55',video='#d43f69',audio='#9b6fd8',design='#ffc46b',document='#a9489a',code='#f0b394',archive='#ef5a46')  # the program's own colours, as in site/live.js
K=dict(image=('صور','images'),video=('فيديو','videos'),audio=('صوت','audio files'),design=('تصميم','design files'),document=('مستندات','documents'),code=('كود','code files'),archive=('ملفات مضغوطة','archives'))
# picture in Arabic, picture in English, height, names, kinds
F=[(6,1,860,'هوية المقهى','Cafe identity',dict(image=90,design=31)),(4,3,780,'فيلم المعرض','Expo film',dict(video=27,audio=14)),
(1,4,860,'تصوير المنتجات','Product photos',dict(image=180)),(5,0,860,'نسخ احتياطية','Backups',dict(archive=7,video=1,design=1)),
(3,2,860,'عقود وفواتير','Contracts and invoices',dict(document=70)),(0,6,712,'website','website',dict(code=141)),(2,5,860,'تصوير زواج 2024','Wedding 2024',dict(image=160,video=1))]
def ring(kinds):
    n=sum(kinds.values()); r=6.6; c=2*math.pi*r; at=0; out=''; gap=1.1 if len(kinds)>1 else 0
    # nothing may be too small to be seen
    share={k:max(v/n,.07) for k,v in kinds.items()}; s=sum(share.values())
    for k,v in share.items():
        l=v/s*c; out+=f'<circle cx="9" cy="9" r="{r}" fill="none" stroke="{C[k]}" stroke-width="3.4" stroke-dasharray="{l-gap:.2f} {c:.2f}" stroke-dashoffset="{-at:.2f}"/>'; at+=l
    return f'<svg viewBox="0 0 18 18" aria-hidden="true"><g transform="rotate(-90 9 9)">{out}</g></svg>'
DIR='<svg class="dir" viewBox="0 0 24 20" aria-hidden="true"><path fill="#d9a441" d="M2 4a2.5 2.5 0 0 1 2.5-2.5h4.6c.7 0 1.300.3 1.800.8L12.500 4H19.500A2.500 2.500 0 0 1 22 6.500V10H2z"/><path fill="#ffd27a" d="M2 7.500h20v8.500a2.500 2.500 0 0 1-2.500 2.500h-15A2.500 2.500 0 0 1 2 16z"/></svg>'
import re
# Where a reader can support the program. The window of the program reads the same line.
SUPPORT=open('support.txt').read().strip()
# The code's address, only while everybody can open it. release.sh counts the stars.
GITHUB=open('github.txt').read().strip(); STARS=int(os.environ.get('STARS') or 0)
HOME='https://pixlorm-des.com/'; MAKER=HOME+'repo/sauds_designer'
# The maker's own mark, taken unchanged from its source file; the page only colours it.
SAUD=re.search(r' d="([^"]+)',open('site/pics/saud.svg').read())[1]
def saud(k): return f'<a class="saud {k}" href="{MAKER}" target="_blank" rel="noopener" aria-label="SaudS designer"><svg viewBox="0 0 298.2 457.8" aria-hidden="true"><use href="#saud"/></svg></a>'
# A system is offered as soon as its file lies in `site`, and never before.
FILE=dict(win='RE-Arrange.exe',mac='RE-Arrange.dmg',linux='RE-Arrange.deb')
READY={k for k,f in FILE.items() if k=='win' or os.path.exists('site/'+f)}
VERSION=re.search(r'version = "(.+?)"',open('Cargo.toml').read())[1]
T=dict(
ar=dict(dir='rtl',up='../',other=('../','English','en'),star='نجمة',home='بيكسلورم',wide=323,
 title='RE Arrange: اعرف ما في المجلد قبل أن تفتحه',about='برنامج لنظام Windows يعرض عدد ملفات كل مجلد وأنواعها بجانب اسمه في File Explorer.',
 h1='اعرف ما في أي مجلد قبل أن تفتحه',p='ترى بجانب كل مجلد عدد ملفاته. وبنقرة واحدة تعرف أنواعها وأحجامها وأسماءها.',
 get='تنزيل لنظام Windows',small='ملف واحد بحجم 5 MB، ولا يحتاج إلى تثبيت.',other_os='البرنامج متاح لنظام Windows فقط في الوقت الحالي.',list='انقر أي مجلد',
 alt='لوحة مجلد {n}: عدد الملفات {t}، {k}',
 h2='أين ذهبت مساحة جهازك؟',p2='حلقة الجمر هي المجلد: لكل نوع من الملفات قوس بقدر ما يشغل من المساحة. انقر قوسًا لترى أكبر ملفاته، أو اختر عمرًا من الأسفل.',
 more='وفي أعلى النافذة أيقونة لكل مكان ولكل قرص، وحلقة تبيّن امتلاء القرص، وزرّا الرجوع والتقدّم.',
 place='أعمالي',total=('73 GB','في 723 ملفًا'),old=('36 GB','لم تتغير منذ أكثر من سنة'),kinds='الأنواع',heavy='الأكبر حجمًا',ages='المساحة حسب آخر تعديل',
 hd='أنظمة التشغيل والإصدارات',pd='اختر نظامك لترى ما يناسبه. والإصدارات الجديدة تصلك تلقائيًا على الأنظمة الثلاثة.',yours='جهازك',
 ht='جرّب المزايا قبل التنزيل',pt='كل المزايا تعمل من أول تشغيل. غيّر أي مفتاح، وشاهد ما يحدث على الشاشة.',
 switches=[('numbers','الأرقام على المجلدات','عدد الملفات بجانب كل مجلد.'),('start','التشغيل مع Windows','يعود البرنامج كلما شغّلت الجهاز.'),
 ('menu','خيار الزر الأيمن','يضيف «اكشف المجلد» إلى قائمة أي مجلد.'),('updates','التحديث التلقائي','ينزل الإصدار الجديد وأنت بعيد عن الجهاز.')],
 hs='يخبرك المجلد بما يستحق انتباهك',ps='ثلاث علامات تظهر وحدها. انقر أي علامة لترى ملفاتها.',
 signs=[('new','الجديد منذ آخر زيارة','يظهر بجانب المجلد عدد الملفات التي وصلت بعد آخر مرة فتحته.'),
 ('poses','برنامج متنكّر','يحذّرك من برنامج يشبه اسمه اسم صورة أو مستند، مثل <bdi>photo.jpg.exe</bdi>. يقرأ الاسم فقط، ولا يغني عن برنامج الحماية.'),
 ('away','في السحابة فقط','ملفات لا تُفتح إلا بالإنترنت. اعرف عددها وحجمها قبل أن تحتاج إليها.')],
 signalt='لوحة مجلد التنزيلات: {n}',loads=('التنزيلات','التصاميم','الفواتير','الصور'),
 support=('هل أفادك البرنامج؟','يمكنك دعم تطويره بأي مبلغ تختاره. تُفتح صفحة الدعم على Ko-fi.','ادعم الأداة'),
 later='غير متاح بعد',screen='شاشة للتجربة',docs='المستندات',again='إعادة التشغيل',menu=('فتح','نسخ','اكشف المجلد'),
 say=dict(hint='انقر أي مجلد على الشاشة، أو غيّر أحد المفاتيح.',numbers1='عادت الأرقام. انقر أي مجلد لترى ما فيه.',numbers0='اختفت الأرقام، ومجلداتك كما هي.',
 start1='أُعيد تشغيل الجهاز، وعادت الأرقام وحدها.',start0='أُعيد تشغيل الجهاز. لن تعود الأرقام حتى تفتح البرنامج.',startx='أُعيد تشغيل الجهاز، والأرقام متوقفة.',
 menu1='أُضيف «اكشف المجلد» إلى القائمة. انقره لتجربه.',menu0='اختفى «اكشف المجلد» من القائمة.',updates1='سيصلك الإصدار الجديد تلقائيًا.',updates0='يبقى إصدارك كما هو حتى تبحث عن الجديد بنفسك.',
 big='هذه نافذة البرنامج. انقرها لإغلاقها.',step1='انقر الملف لنقله إلى Documents.',step2='هذا مثال على الرسالة. انقر More info ثم Run anyway.',closed='أُغلقت الرسالة ولم يعمل البرنامج. انقر الملف لتحاول من جديد.',white='هذه نافذة Smart App Control. تمنع البرنامج لأنه غير موقَّع رقميًا بعد. لا تُوقف حماية جهازك من أجله.',towhite='ظهرت لك نافذة بيضاء؟',toblue='العودة إلى النافذة الزرقاء',step3='ظهرت الأرقام، والبرنامج يعمل الآن في الخلفية.',
 same='الملف سليم ومطابق للأصل.',other='هذا الملف مختلف. نزّله من جديد.',busy='جارٍ التحقق...'),
 speed=('842,000','ملف','عدّها البرنامج في ثانيتين على جهازنا. وتختلف السرعة من جهاز إلى آخر. ويعرض العدد ولو بلغ مليار ملف، مختصرًا وواضحًا.','شاهد العدّ بالسرعة نفسها','كل جمرة 10,000 ملف'),
 check=('تأكد من الملف قبل فتحه','يتم التحقق داخل المتصفح، ولا يُرسل الملف إلى أي مكان.'),
 systems=[('win','<bdi>Windows 10</bdi> <span class="one">و<bdi>Windows 11</bdi></span>','Windows',[('نوع الجهاز','<bdi>64-bit</bdi>'),('إصدار البرنامج',None),('مُجرَّب على','<bdi>Windows 11</bdi> حتى الآن')],1),('mac','<bdi>macOS</bdi>','macOS',[('نوع الجهاز','<bdi>Apple silicon</bdi> و<bdi>Intel</bdi>'),('إصدار البرنامج',None),('مُجرَّب على','<bdi>macOS 26</bdi>'),('المتاح','نافذة البرنامج وخيار الزر الأيمن')],1),('linux','<bdi>Linux</bdi>','Linux',[('نوع الجهاز','<bdi>64-bit</bdi>'),('إصدار البرنامج',None),('مُجرَّب على','<bdi>Ubuntu 22.04</bdi>'),('المتاح','نافذة البرنامج وخيار الزر الأيمن')],1)],
 get_for='تنزيل لنظام {n}',only='الأرقام على المجلدات متاحة لنظام Windows فقط حتى الآن.',
 first=dict(mac='انقل البرنامج إلى مجلد Applications، ثم افتحه. قد يمنعه macOS في المرة الأولى، لأنه لا يحمل توقيعًا من Apple بعد. للسماح به: افتح <bdi class="one">System Settings</bdi>، ثم <bdi class="one">Privacy &amp; Security</bdi>، ثم اضغط <bdi class="one">Open Anyway</bdi>.',
  linux='الملف لأنظمة <bdi>Ubuntu</bdi> و<bdi>Debian</bdi> و<bdi class="one">Linux Mint</bdi>. افتحه واضغط <bdi class="one">Install</bdi>، أو اكتب في <bdi>Terminal</bdi>: <code dir="ltr">sudo apt install ./RE-Arrange.deb</code>. إذا كان نظامك مختلفًا، <a href="{up}RE-Arrange-linux.tar.gz" download>نزّل الملف المضغوط</a>، ثم فك ضغطه وافتح <bdi class="one">re-arrange</bdi>.'),one='تنزيل',sum='التحقق من الملف (SHA-256)',
 h3='خفيف، ولا يغيّر ملفاتك',
 facts=[('ملفاتك في أمان','يقرأ البرنامج ملفاتك فقط. لا يحذفها، ولا ينقلها، ولا يغيّر أسماءها.'),
 ('خفيف على الجهاز','يعمل في الخلفية بهدوء، ولا يشغل المعالج عندما لا تتصفح ملفاتك. واستخدم 44 MB من الذاكرة بعد ساعتين من التشغيل.'),
 ('يحدّث نفسه','ينزل الإصدار الجديد ويحل محل القديم وحده، على Windows وmacOS وLinux. وإذا لم يعمل، يعود الإصدار السابق.'),
 ('خصوصيتك محفوظة','لا يرسل أي معلومة عنك أو عن ملفاتك. يتصل بالإنترنت ليبحث عن إصدار جديد فقط، ويمكنك إيقاف ذلك.'),
 ('لا يؤثر في برامجك','تظهر الأرقام في طبقة شفافة فوق النافذة، ولا يعدّل البرنامج أي برنامج آخر.'),
 ('أين تظهر الأرقام؟','في File Explorer، وفي rustyfiles، مدير الملفات المكتوب بلغة Rust مثله. أما نافذة البرنامج فتفتح أي مجلد، مهما كان المستكشف الذي تستخدمه.')],
 h4='كيف تبدأ',
 steps=[('ضع الملف في مكان ثابت، مثل مجلد Documents.',''),('افتحه مرة واحدة.','قد يعرض Windows رسالة تحذير، لأن البرنامج جديد ولا يحمل توقيعًا رقميًا بعد. اضغط More info ثم Run anyway.'),('افتح أي مجلد في File Explorer، وستجد الأرقام بجانب المجلدات.','يمكنك إغلاق نافذة البرنامج، وستبقى الأرقام.')],
 off='لإزالة البرنامج: أوقف مزاياه من نافذته، ثم احذف الملف.',made='مكتوب بلغة Rust.',mit='مفتوح المصدر برخصة MIT',legal='رخص المكتبات',
 ends=dict(get='التنزيل',use='ابدأ',help='المساعدة والدعم',tour='جرّب المزايا',how='كيف تبدأ',bug='أبلغ عن مشكلة',code='الكود على GitHub')),
en=dict(dir='ltr',up='',other=('ar/','العربية','ar'),star='Star',home='Pixlorm',wide=339,
 title='RE Arrange: know what is in a folder before you open it',about='A Windows program that shows the number and kinds of files beside every folder in File Explorer.',
 h1='Know what is in a folder before you open it',p='See the number of files beside every folder. One click shows their kinds, sizes and names.',
 get='Download for Windows',small='One 5 MB file, nothing to install.',other_os='The program is only available for Windows right now.',list='Click any folder',
 alt='The panel of the folder {n}: {t} files, {k}',
 h2='Where did your space go?',p2='The ring of embers is the folder: every kind of file has an arc as long as the space it takes. Click an arc to see its largest files, or pick an age below.',
 more='Along the top there is an icon for every place and drive, a ring that shows how full each drive is, and buttons to go back and forward.',
 place='My work',total=('73 GB','in 723 files'),old=('36 GB','not changed for over a year'),kinds='Kinds',heavy='Largest files',ages='Space by last change',
 hd='Systems and versions',pd='Choose your system to see what fits it. New versions reach you automatically on all three.',yours='Your computer',
 ht='Try the features before you download',pt='Every feature works from the first start. Flip a switch and watch the screen.',
 switches=[('numbers','Numbers on folders','The number of files beside every folder.'),('start','Start with Windows','The program comes back whenever you start your computer.'),
 ('menu','Right-click menu','Adds “Look inside” to the menu of any folder.'),('updates','Automatic updates','A new version is downloaded while you are away.')],
 hs='The folder tells you what deserves a look',ps='Three marks appear by themselves. Click one to see its files.',
 signs=[('new','New since your last visit','The number of files that arrived after you last opened the folder.'),
 ('poses','Program in disguise','Warns you of a program whose name looks like that of a picture or a document, such as photo.jpg.exe. It reads the name only and does not replace your antivirus.'),
 ('away','Only in the cloud','Files that need the internet to open. Know how many there are, and how large, before you need them.')],
 signalt='The panel of the folder Downloads: {n}',loads=('Downloads','Design','Invoices','Photos'),
 support=('Is the program useful to you?','You can support its development with any amount you like. The support page opens on Ko-fi.','Support this tool'),
 later='Not available yet',screen='A screen to try things on',docs='Documents',again='Restart',menu=('Open','Copy','Look inside'),
 say=dict(hint='Click any folder on the screen, or flip a switch.',numbers1='The numbers are back. Click any folder to see what is in it.',numbers0='The numbers are gone. Your folders are as they were.',
 start1='The computer has restarted, and the numbers came back by themselves.',start0='The computer has restarted. The numbers stay away until you open the program.',startx='The computer has restarted, and the numbers are turned off.',
 menu1='“Look inside” is now in the menu. Click it to try it.',menu0='“Look inside” is gone from the menu.',updates1='New versions will reach you automatically.',updates0='Your version stays as it is until you look for a new one.',
 big='This is the window of the program. Click it to close it.',step1='Click the file to move it to Documents.',step2='This is an example of the message. Click More info, then Run anyway.',closed='The message is closed and the program did not run. Click the file to try again.',white='This is Smart App Control. It blocks the program because it has no digital signature yet. Do not turn off your protection for it.',towhite='Did you get a white window?',toblue='Back to the blue window',step3='The numbers are here, and the program now runs in the background.',
 same='The file is intact and matches the original.',other='This file is different. Download it again.',busy='Checking...'),
 speed=('842,000','files','The program counted them in two seconds on our computer. The speed differs from one computer to the next. It can show a count of a billion files, shortened to fit.','Watch it at the same speed','Each coal is 10,000 files'),
 check=('Verify the file before you open it','This happens in your browser. The file is not sent anywhere.'),
 systems=[('win','<span class="one">Windows 10</span> <span class="one">&amp; Windows 11</span>','Windows',[('Computer','64-bit'),('Program version',None),('Tested on','Windows 11 so far')],1),('mac','macOS','macOS',[('Computer','Apple silicon and Intel'),('Program version',None),('Tested on','macOS 26'),('What you get','The window and the right-click entry')],1),('linux','Linux','Linux',[('Computer','64-bit'),('Program version',None),('Tested on','Ubuntu 22.04'),('What you get','The window and the right-click entry')],1)],
 get_for='Download for {n}',only='The numbers on folders are only available for Windows so far.',
 first=dict(mac='Move the program to Applications, then open it. macOS may stop it the first time, because it has no signature from Apple yet. To allow it, open <bdi class="one">System Settings</bdi>, then <bdi class="one">Privacy &amp; Security</bdi>, and choose <bdi class="one">Open Anyway</bdi>.',
  linux='This file is for Ubuntu, Debian and <span class="one">Linux Mint</span>. Open it and choose <span class="one">Install</span>, or type in Terminal: <code>sudo apt install ./RE-Arrange.deb</code>. On another system, <a href="{up}RE-Arrange-linux.tar.gz" download>download the archive</a>, unpack it and open <span class="one">re-arrange</span>.'),one='Download',sum='Verify the file (SHA-256)',
 h3='Light, and it never changes your files',
 facts=[('Your files are safe','The program only reads your files. It never deletes, moves or renames them.'),
 ('Easy on your computer','It runs quietly in the background and leaves the processor alone while you are not browsing. It used 44 MB of memory after running for two hours.'),
 ('It updates itself','A new version is downloaded and replaces the old one by itself, on Windows, macOS and Linux. If it does not work, the previous version comes back.'),
 ('Your privacy is kept','It sends nothing about you or your files. It goes online only to look for a new version, and you can turn that off.'),
 ('Your other programs stay as they are','The numbers appear on a clear layer above the window. No other program is changed.'),
 ('Where do the numbers appear?','In File Explorer, and in rustyfiles, a file manager written in Rust like this one. The window opens any folder, whichever file manager you use.')],
 h4='Getting started',
 steps=[('Keep the file somewhere permanent, such as Documents.',''),('Open it once.','Windows may show a warning, because the program is new and has no digital signature yet. Choose More info, then Run anyway.'),('Open any folder in File Explorer. The numbers are beside the folders.','You can close the window. The numbers stay.')],
 off='To remove the program, turn off its features in its window, then delete the file.',made='Written in Rust.',mit='Open source, MIT licence',legal='Library licences',
 ends=dict(get='Download',use='Get started',help='Help and support',tour='Try the features',how='How to begin',bug='Report a problem',code='Code on GitHub')))
LOGO=dict(
 win='<path d="M1 1h10.500v10.500H1zM12.500 1H23v10.500H12.500zM1 12.500h10.500V23H1zM12.500 12.500H23V23H12.500z"/>',
 mac='<path d="M12.152 6.896c-.948 0-2.415-1.078-3.96-1.04-2.04.027-3.91 1.183-4.961 3.014-2.117 3.675-.546 9.103 1.519 12.09 1.013 1.454 2.208 3.09 3.792 3.039 1.52-.065 2.09-.987 3.935-.987 1.831 0 2.35.987 3.96.948 1.637-.026 2.676-1.48 3.676-2.948 1.156-1.688 1.636-3.325 1.662-3.415-.039-.013-3.182-1.221-3.22-4.857-.026-3.04 2.48-4.494 2.597-4.559-1.429-2.09-3.623-2.324-4.39-2.376-2-.156-3.675 1.09-4.61 1.09zM15.53 3.83c.843-1.012 1.4-2.427 1.245-3.83-1.207.052-2.662.805-3.532 1.818-.78.896-1.454 2.338-1.273 3.714 1.338.104 2.715-.688 3.559-1.701"/>',
 linux='<path fill-rule="evenodd" d="M12 .8C9.200.8 7.700 2.900 7.700 5.800c0 2.100.1 3.300-1 5.100-1.200 1.900-2.700 4.100-2.700 6.500 0 .5.1.9.2 1.300-.6.500-1.500.7-2 1.200-.7.800.1 1.400.6 2 .5.700.9 1.400 2 1.500 1.400.1 2.600-.7 3.900-.7h6.600c1.300 0 2.500.8 3.900.7 1.100-.1 1.500-.8 2-1.500.5-.6 1.300-1.200.6-2-.5-.5-1.400-.7-2-1.200.1-.4.2-.8.2-1.300 0-2.400-1.500-4.600-2.700-6.500-1.100-1.800-1-3-1-5.100C16.300 2.900 14.800.8 12 .8zM10.300 4.300c.6 0 1 .6 1 1.300s-.4 1.300-1 1.300-1-.6-1-1.300.4-1.300 1-1.300zm3.400 0c.6 0 1 .6 1 1.300s-.4 1.300-1 1.300-1-.6-1-1.300.4-1.300 1-1.300zM12 7.300c.9 0 2 .5 2 1s-1.100 1.300-2 1.300-2-.8-2-1.300 1.100-1 2-1zm0 3.600c2.600 0 4.700 3.400 4.700 6.300 0 2.200-2 3.300-4.700 3.300s-4.700-1.100-4.700-3.300c0-2.900 2.100-6.300 4.700-6.300z"/>')
# From Lucide, the set that the program itself uses.
I=dict(
 new='<path d="M11.017 2.814a1 1 0 0 1 1.966 0l1.051 5.558a2 2 0 0 0 1.594 1.594l5.558 1.051a1 1 0 0 1 0 1.966l-5.558 1.051a2 2 0 0 0-1.594 1.594l-1.051 5.558a1 1 0 0 1-1.966 0l-1.051-5.558a2 2 0 0 0-1.594-1.594l-5.558-1.051a1 1 0 0 1 0-1.966l5.558-1.051a2 2 0 0 0 1.594-1.594z"/><path d="M20 2v4"/><path d="M22 4h-4"/><circle cx="4" cy="20" r="2"/>',
 poses='<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"/><path d="M12 9v4"/><path d="M12 17h.01"/>',
 away='<path d="M17.5 19H9a7 7 0 1 1 6.71-9h1.79a4.5 4.5 0 1 1 0 9"/>',
 safe='<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="m9 12 2 2 4-4"/>',
 star='<path d="M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.123 2.123 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.123 2.123 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.122 2.122 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.122 2.122 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.122 2.122 0 0 0 1.597-1.16z"/>',
 light='<path d="M14.086 18.412A2 2 0 0 1 12.67 19H5v-7.672a2 2 0 0 1 .586-1.414L11.75 3.75a6 6 0 1 1 8.49 8.49z"/><path d="M16 8 2 22"/><path d="M17.488 15H9"/>',
 renew='<path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M8 16H3v5"/>',
 private='<rect width="18" height="11" x="3" y="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/>',
 apart='<path d="M12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83z"/><path d="M2 12a1 1 0 0 0 .58.91l8.6 3.91a2 2 0 0 0 1.65 0l8.58-3.9A1 1 0 0 0 22 12"/><path d="M2 17a1 1 0 0 0 .58.91l8.6 3.91a2 2 0 0 0 1.65 0l8.58-3.9A1 1 0 0 0 22 17"/>',
 where='<path d="M10.7 20H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H20a2 2 0 0 1 2 2v4.1"/><path d="m21 21-1.9-1.9"/><circle cx="17" cy="17" r="3"/>',
 numbers='<line x1="4" x2="20" y1="9" y2="9"/><line x1="4" x2="20" y1="15" y2="15"/><line x1="10" x2="8" y1="3" y2="21"/><line x1="16" x2="14" y1="3" y2="21"/>',
 start='<path d="M12 2v10"/><path d="M18.4 6.6a9 9 0 1 1-12.77.04"/>',
 menu='<path d="M14 4.1 12 6"/><path d="m5.1 8-2.9-.8"/><path d="m6 12-1.9 2"/><path d="M7.2 2.2 8 5.1"/><path d="M9.037 9.69a.498.498 0 0 1 .653-.653l11 4.5a.5.5 0 0 1-.074.949l-4.349 1.041a1 1 0 0 0-.74.739l-1.04 4.35a.5.5 0 0 1-.95.074z"/>',
 updates='<path d="M12 21v-8"/><path d="M5 16.748A7 7 0 1 1 15.71 9h1.79a4.5 4.5 0 0 1 1.5 8.742"/><path d="m9 18 3 3 3-3"/>',
 keep='<path d="M2 13h8"/><path d="M2 9V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H20a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2v-1"/><path d="m7 16 3-3-3-3"/>',
 open='<path d="M9 9.003a1 1 0 0 1 1.517-.859l4.997 2.997a1 1 0 0 1 0 1.718l-4.997 2.997A1 1 0 0 1 9 14.996z"/><circle cx="12" cy="12" r="10"/>',
 browse='<path d="m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2"/>',
 time='<line x1="10" x2="14" y1="2" y2="2"/><line x1="12" x2="15" y1="14" y2="11"/><circle cx="12" cy="14" r="8"/>',
 check='<path d="M10.5 22H6a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.706.706l3.588 3.588A2.4 2.4 0 0 1 20 8v6"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="m14 20 2 2 4-4"/>',
 again='<path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/>',
 lang='<path d="m5 8 6 6"/><path d="m4 14 6-6 2-3"/><path d="M2 5h12"/><path d="M7 2h1"/><path d="m22 22-5-10-5 10"/><path d="M14 18h6"/>')
def ico(k): return f'<svg class="ico" viewBox="0 0 24 24" aria-hidden="true">{I[k]}</svg>'
MARK='<svg class="os" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12"/></svg>'
FACT=('safe','light','renew','private','apart','where')
STEP=('keep','open','browse')
def coal(n):
    # The same uneven piece as in the heaps, turned a little for each.
    def ragged(r,seed): return 'M'+'L'.join(f'{12+math.cos(a)*q:.1f} {12+math.sin(a)*q:.1f}' for a,q in ((seed*1.7+k*2*math.pi/7+.22*math.sin(seed*5+k*3),r*(.93+.09*math.sin(seed*7+k*2.3))) for k in range(7)))+'z'
    return f'<svg class="coal" viewBox="0 0 24 24" aria-hidden="true"><path d="{ragged(10.6,n+1)}"/><path d="{ragged(6.2,n+3)}"/></svg>'
# The bed of coals under each system: ash until it is chosen.
def ragged(r,seed): return 'M'+'L'.join(f'{math.cos(a)*q:.1f} {math.sin(a)*q:.1f}' for a,q in ((seed*1.7+k*2*math.pi/7+.22*math.sin(seed*5+k*3),r*(.93+.09*math.sin(seed*7+k*2.3))) for k in range(7)))+'z'
def glow(name,a,b): return f'<radialGradient id="{name}" cx=".46" cy=".42" r=".62"><stop offset=".2" stop-color="{a}"/><stop offset="1" stop-color="{b}"/></radialGradient>'
SHAPES='<svg width="0" height="0" class="shapes" aria-hidden="true"><defs>'+glow('ash0','#5a4a50','#33272c')+glow('ash1','#4b3d43','#2a2025')+glow('hot0','#ffedb8','#ff8f3c')+glow('hot1','#ffd083','#ee5f2c')+''.join(f'<path id="coal{n}" d="{ragged(11.4,n+1)}"/>' for n in range(6))+'<symbol id="saud" viewBox="0 0 298.2 457.8"><path fill-rule="evenodd" d="'+SAUD+'"/></symbol></defs></svg>'
def bed():
    ash=hot=''
    for row,many in enumerate((12,9,5)):
        for i in range(many):
            d=abs(i-(many-1)/2); x=120+(i-(many-1)/2)*19+2*math.sin(row*9+i*4); y=54-row*15.5+1.5*math.sin(i*5+row)
            use=f'<use href="#coal{(row*5+i*2)%6}" x="{x:.1f}" y="{y:.1f}"'; k=1 if (row+i*3)%4==1 else 0
            ash+=f'{use} fill="url(#ash{k})"/>'; hot+=f'{use} fill="url(#hot{k})" style="--d:{int(d*45+row*70)}ms"/>'
    return f'<svg class="coals" viewBox="0 0 240 66" aria-hidden="true"><g>{ash}</g><g class="hot-coals">{hot}</g></svg>'
def logo(k): return f'<svg class="os" viewBox="0 0 24 24" aria-hidden="true">{LOGO[k]}</svg>'
NOW=f'<bdi>Version {VERSION}</bdi>'
e=html.escape
for l,t in T.items():
    en=l=='en'; u=t['up']; rows=''
    for i,(ia,ie,high,na,ne,kinds) in enumerate(F):
        n=ne if en else na; tot=sum(kinds.values()); words=('، ',', ')[en].join((f'{v} {K[k][1][:-1] if v==1 else K[k][1]}' if en else f'{K[k][0]} {v}') for k,v in kinds.items())
        alt=t['alt'].format(n=n,t=tot,k=words); src=f'{u}pics/panel-{l}-{ie if en else ia}.webp'
        if i==0: first=(src,alt,high)
        rows+=f'''
          <button type="button" aria-pressed="{str(i==0).lower()}" data-src="{src}" data-high="{high}" data-alt="{e(alt)}">{DIR}<span dir="auto">{e(n)}</span><span class="count">{ring(kinds)}{tot}</span></button>'''
    facts=''.join(f'\n        <div><span class="mark">{coal(n)}{ico(FACT[n])}</span><dt>{e(a)}</dt><dd>{e(b)}</dd></div>' for n,(a,b) in enumerate(t['facts']))
    say=t['say']
    tabs=''.join(f'''
          <button type="button" role="tab" id="tab-{k}" aria-controls="for-{k}" aria-selected="{str(n==0).lower()}" tabindex="{0 if n==0 else -1}" data-system="{system}"><small class="mine" hidden>{t['yours']}</small>{logo(k)}<span>{name}</span>{bed()}</button>''' for n,(k,name,system,rows_,on) in enumerate(t['systems']))
    systems=''.join(f'''
          <div role="tabpanel" id="for-{k}" aria-labelledby="tab-{k}"{'' if n==0 else ' hidden'}>
            {'<dl>'+''.join(f'<div><dt>{a}</dt><dd>{b or NOW}</dd></div>' for a,b in needs)+f'</dl><a class="get" href="{u}{FILE[k]}" download>{logo(k)}{e(t["get_for"].format(n=system))}</a>'+('' if k=="win" else f'<div class="notes"><p>{t["first"][k].replace("{up}",u)}</p><p>{e(t["only"])}</p></div>') if k in READY else f'<p>{e(t["other_os"]) if READY=={"win"} else ""}</p><button type="button" class="get" disabled>{logo(k)}{e(t["later"])}</button>'}
          </div>''' for n,(k,name,system,needs,on) in enumerate(t['systems']))
    switches=''.join(f'''
        <button type="button" role="switch" aria-checked="true" data-key="{k}">{ico(k)}<span><b>{e(a)}</b> <small>{e(b)}</small></span><i></i></button>''' for k,a,b in t['switches'])
    def folder(f,tag):
        ia,ie,high,na,ne,kinds=f
        return f'<li><{tag}>{DIR}<span dir="auto">{e(ne if en else na)}</span><span class="count">{ring(kinds)}{sum(kinds.values())}</span></{tag.split()[0]}></li>'
    desk=''.join(folder(f,f'button type="button" data-n="{f[1] if en else f[0]}" data-high="{f[2]}"') for f in F[:5])
    done=''.join(folder(f,'div') for f in F[:5])
    marks=''.join(f'''
        <button type="button" aria-pressed="{str(n==0).lower()}" data-src="{u}pics/sign-{l}-{k}.webp" data-high="{high}" data-alt="{e(t['signalt'].format(n=a))}">{ico(k)}<span><b>{e(a)}</b> <small>{b}</small></span></button>''' for n,((k,a,b),high) in enumerate(zip(t['signs'],(960,756,1242))))
    plus=lambda n: f'<em class="plus" dir="ltr">+{n}</em>'
    warn=f'<em class="fake">{ico("poses")}</em>'
    look=''.join(f'<li><{tag}>{DIR}<span dir="auto">{e(name)}</span><span class="count">{ring(kinds)}{sum(kinds.values())}{more}</span></{tag.split()[0]}></li>' for name,kinds,more,tag in zip(t['loads'],
        (dict(archive=40,video=1,design=1,document=2),dict(design=37,image=8),dict(document=24),dict(image=160,video=1)),(plus(4)+warn,plus(1),'',''),('button type="button"','div','div','div')))
    menu=''.join(f'<button type="button" role="menuitem"{" class=ours" if n==2 else ""}>{e(m)}</button>' for n,m in enumerate(t['menu']))
    told=''.join(f' data-{k}="{e(v)}"' for k,v in say.items())
    steps=''.join(f'\n          <li><button type="button"{" aria-current=step" if n==0 else ""}>{ico(STEP[n])}<b>{e(a)}</b>{"<small>"+e(b)+"</small>" if b else ""}</button></li>' for n,(a,b) in enumerate(t['steps']))
    a,b,c=t['support']
    thanks=f'<aside class="wrap support"><div><b>{e(a)}</b><p>{e(b)}</p></div><a href="{e(SUPPORT)}" target="_blank" rel="noopener"><img src="{u}pics/ko-fi.webp" alt="" width="132" height="106">{e(c)}</a></aside>\n' if SUPPORT else ''
    code=f'<a class="code" href="{e(GITHUB)}" target="_blank" rel="noopener"><span>{MARK}<i>GitHub</i></span><span class="stars">{ico("star")}<i>{t["star"]}</i><bdi>{STARS or ""}</bdi></span></a>\n      ' if GITHUB else ''
    source=f'<a href="{e(GITHUB)}/blob/main/LICENSE" target="_blank" rel="noopener">{e(t["mit"])}</a>' if GITHUB else ''
    # Where the page ends: what a visitor may still want, and only what is really there.
    d=t['ends']; out=' target="_blank" rel="noopener"'
    group=lambda name,links: f'<div><b>{e(name)}</b><ul>'+''.join(f'<li>{a}</li>' for a in links if a)+'</ul></div>'
    ends=group(d['get'],[f'<a href="{u}{FILE[k]}" download>{logo(k)}<bdi>{n}</bdi></a>' for k,n in (('win','Windows'),('mac','macOS'),('linux','Linux')) if k in READY])
    ends+=group(d['use'],[f'<a href="#try">{e(d["tour"])}</a>',f'<a href="#start">{e(d["how"])}</a>',f'<a href="{u}RE-Arrange.exe.sha256">{e(t["sum"])}</a>'])
    ends+=group(d['help'],[GITHUB and f'<a href="{e(GITHUB)}/issues"{out}>{e(d["bug"])}</a>',GITHUB and f'<a href="{e(GITHUB)}"{out}>{e(d["code"])}</a>',SUPPORT and f'<a href="{e(SUPPORT)}"{out}>{e(t["support"][2])}</a>'])
    page=f'''<!doctype html>
<html lang="{l}" dir="{t['dir']}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{e(t['title'])}</title>
<meta name="description" content="{e(t['about'])}">
<meta name="theme-color" content="#0f0a0c">
<meta property="og:title" content="{e(t['title'])}">
<meta property="og:description" content="{e(t['about'])}">
<link rel="icon" href="{u}pics/icon.png">
<link rel="preload" href="{u}fonts/plex-600.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="{u}style.css">
<script src="{u}page.js" defer></script>
<script src="{u}files-{l}.js" defer></script>
<script src="{u}live.js" defer></script>
<script src="{u}try.js" defer></script>
<noscript><style>[role=tabpanel][hidden], .stage > [hidden] {{ display: block; }}</style></noscript>
</head>
<body>
<div class="top">
  <header class="wrap">
    <div class="who">
      <div class="name" dir="ltr"><img src="{u}pics/icon.png" alt="" width="96" height="96"><span><b>RE</b> Arrange</span></div>
      <a class="home" href="{HOME}" target="_blank" rel="noopener"><picture><source media="(max-width: 760px)" srcset="{u}pics/pixlorm.svg" width="24" height="24"><img src="{u}pics/pixlorm-{l}.svg" alt="{t['home']}" width="{t['wide']}" height="60"></picture></a>
      {saud("top-mark")}
    </div>
    <div class="who">
      {code}<a class="lang" href="{t['other'][0]}" lang="{t['other'][2]}">{ico('lang')}<i>{t['other'][1]}</i></a>
    </div>
  </header>
  <main class="wrap hero">
    <div>
      <h1>{e(t['h1'])}</h1>
      <p>{e(t['p'])}</p>
      <a class="get" href="{u}RE-Arrange.exe" download>{logo('win')}{e(t['get'])}</a>
      <span class="small" data-other="{e(t['other_os'])}">{e(t['small'])}</span>
      <ul class="for"><li><a href="#systems" data-pick="win">{logo('win')}<span>{t['systems'][0][1]}</span></a></li><li>{NOW}</li></ul>
    </div>
    <div class="demo">
      <div class="files" role="group" aria-label="{e(t['list'])}">
        <strong>{e(t['list'])}</strong>{rows}
      </div>
      <div class="panel" aria-live="polite"><img src="{first[0]}" alt="{e(first[1])}" width="626" height="{first[2]}"></div>
    </div>
  </main>
</div>
<section class="fire">
  <div class="wrap">
    <div class="say"><h2>{e(t['h2'])}</h2><p>{e(t['p2'])}</p><p>{e(t['more'])}</p></div>
    <div class="live">
      <div class="head"><strong>{e(t['place'])}</strong><span><bdi>{t['total'][0]}</bdi> {e(t['total'][1])}</span><button type="button" class="old" aria-pressed="false"><bdi>{t['old'][0]}</bdi> {e(t['old'][1])}</button></div>
      <div class="bed"><canvas aria-hidden="true"></canvas></div>
      <div class="ages" role="group" aria-label="{e(t['ages'])}"></div>
      <div class="under">
        <div><h3>{e(t['kinds'])}</h3><div class="kinds"></div></div>
        <div class="list"><h3>{e(t['heavy'])} <span class="told" aria-live="polite"></span></h3><ul></ul></div>
      </div>
    </div>
  </div>
</section>
<div class="rest"{told}>
<section class="night">
  <div class="wrap">
    <div class="systems" id="systems">
      <h2>{e(t['hd'])}</h2>
      <p>{e(t['pd']).replace('{v}',NOW)}</p>
      {SHAPES}
      <div class="board">
        <div class="pick" role="tablist" aria-label="{e(t['hd'])}">{tabs}
        </div>
        <div class="needs">{systems}
        </div>
      </div>
    </div>
    <div class="part" id="try">
      <h2>{e(t['ht'])}</h2>
      <p>{e(t['pt'])}</p>
      <div class="try">
        <div class="switches">{switches}
        </div>
        <div class="screen" role="group" aria-label="{e(t['screen'])}">
          <div class="win"><div class="bar"><span>{e(t['docs'])}</span><svg viewBox="0 0 44 10" aria-hidden="true"><path d="M1 5h8M18.500 1.500h7v7h-7zM35 1l8 8m0-8-8 8"/></svg></div><ul>{desk}</ul></div>
          <div class="peek" hidden><img alt="" width="626" height="860"></div>
          <div class="menu" role="menu" hidden>{menu}</div>
          <button type="button" class="big" hidden><img alt="{e(say['big'])}" width="1220" height="760"></button>
          <p class="note" aria-live="polite">{e(say['hint'])}</p>
          <div class="tray"><button type="button" class="again">{ico('again')}{e(t['again'])}</button>{NOW}</div>
          <div class="boot" hidden>{logo('win')}<i></i></div>
        </div>
      </div>
    </div>
    <div class="part signs">
      <h2>{e(t['hs'])}</h2>
      <p>{e(t['ps'])}</p>
      <div class="try">
        <div class="marks" role="group" aria-label="{e(t['hs'])}">{marks}
        </div>
        <div class="screen look">
          <div class="win"><div class="bar"><span>{e(t['docs'])}</span><svg viewBox="0 0 44 10" aria-hidden="true"><path d="M1 5h8M18.500 1.500h7v7h-7zM35 1l8 8m0-8-8 8"/></svg></div><ul>{look}</ul></div>
          <div class="sheet" aria-live="polite"><img src="{u}pics/sign-{l}-new.webp" alt="{e(t['signalt'].format(n=t['signs'][0][1]))}" width="626" height="960" loading="lazy"></div>
        </div>
      </div>
    </div>
  </div>
</section>
<section class="hot">
  <div class="wrap">
    <div>
      <h2>{e(t['h3'])}</h2>
      <div class="speed">
        <div class="much"><strong><bdi>{t['speed'][0]}</bdi> {e(t['speed'][1])}</strong><p>{e(t['speed'][2])}</p><button type="button">{ico('time')}{e(t['speed'][3])}</button></div>
        <div class="row"><div class="dots" aria-hidden="true">{'<i></i>'*84}</div><small>{e(t['speed'][4])}</small></div>
      </div>
      <dl class="facts">{facts}
      </dl>
    </div>
  </div>
</section>
<section class="gold">
  <div class="wrap">
    <div class="start" id="start">
      <h2>{e(t['h4'])}</h2>
      <div class="try">
        <div>
          <ol>{steps}
          </ol>
          <a class="get" href="{u}RE-Arrange.exe" download>{logo('win')}{e(t['get'])}</a>
          <span class="small">{e(t['off'])}</span>
          <div class="check" data-sum="{u}RE-Arrange.exe.sha256"><label><input type="file" accept=".exe">{ico('check')}{e(t['check'][0])}</label> <small aria-live="polite">{e(t['check'][1])}</small></div>
        </div>
          <div class="screen stage">
            <div class="s1"><button type="button" class="file"><img src="{u}pics/icon.png" alt="" width="96" height="96"><bdi>RE-Arrange.exe</bdi></button><div class="into">{DIR}<bdi>Documents</bdi></div></div>
            <div class="s2" hidden>
              <div class="blue" dir="ltr" lang="en"><button type="button" class="shut" aria-label="Close"><svg viewBox="0 0 10 10" aria-hidden="true"><path d="M.5.5l9 9m0-9-9 9"/></svg></button><b>Windows protected your PC</b><p>Microsoft Defender SmartScreen prevented an unrecognized app from starting. Running this app might put your PC at risk.</p><button type="button" class="more">More info</button><dl class="which" hidden><dt>App:</dt><dd>RE-Arrange.exe</dd><dt>Publisher:</dt><dd>Unknown publisher</dd></dl><div class="act"><button type="button" class="run" hidden>Run anyway</button><button type="button" class="dont">Don’t run</button></div></div>
              <div class="white" dir="ltr" lang="en" hidden><b>Smart App Control blocked an app that may be unsafe</b><p>We blocked C:\\Users\\You\\Documents\\RE-Arrange.exe because we could not verify its publisher to confirm it was safe to run.</p><p>This app has been blocked to help protect your device and data. Microsoft will review the app to confirm whether it’s safe.</p><p>Have general feedback? Share it in Feedback Hub.</p><em>Learn more about Smart App Control</em><div class="act"><button type="button" class="okay">Okay</button><span>Get apps from the Store</span></div></div>
            </div>
            <div class="s3" hidden><div class="win"><div class="bar"><span>{e(t['docs'])}</span><svg viewBox="0 0 44 10" aria-hidden="true"><path d="M1 5h8M18.500 1.500h7v7h-7zM35 1l8 8m0-8-8 8"/></svg></div><ul>{done}</ul></div></div>
            <div class="foot"><p class="note" aria-live="polite">{e(say['step1'])}</p><button type="button" class="swap" hidden>{e(say['towhite'])}</button></div>
          </div>
      </div>
    </div>
  </div>
</section>
</div>
{thanks}<footer class="wrap">
  <div class="who">{saud("end-mark")}<a class="home" href="{HOME}" target="_blank" rel="noopener"><img src="{u}pics/pixlorm-{l}.svg" alt="{t['home']}" width="{t['wide']}" height="60"></a></div>
  <nav>{ends}</nav>
  <p><span>{e(t['made'])}</span><a href="{u}licences.txt">{e(t['legal'])}</a>{source}<span class="now">{NOW}</span></p>
</footer>
</body>
</html>
'''
    os.makedirs('site/ar',exist_ok=True)
    open('site/index.html' if en else 'site/ar/index.html','w',encoding='utf8',newline='\n').write(page)
# English used to live at en/: whoever still has that address is taken to the front page.
os.makedirs('site/en',exist_ok=True)
open('site/en/index.html','w',encoding='utf8',newline='\n').write('<!doctype html>\n<html lang="en">\n<head>\n<meta charset="utf-8">\n<meta http-equiv="refresh" content="0; url=../">\n<title>RE Arrange</title>\n</head>\n<body><a href="../">RE Arrange</a></body>\n</html>\n')
