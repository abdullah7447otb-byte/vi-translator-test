## برقاوي 1.7.1 (للماك)

### من تحديث المطور (1.5.1 و1.6)
- **سكربت صفحات اللعبة الجديد (13):**
  - فهرس الخريطة يتعرّب: الأقسام والعناوين وأنواع الأماكن.
  - مربع المكان في الخريطة يتعرّب كامل: الحراسة، قيمة الغنيمة، المقتنيات الثمينة وغيرها.
  - أزرار الخريطة تنقرأ كلها، حتى «إضافة علامة» الرمادية.
  - لكل جزء من الخريطة مفتاحه في «صفحات اللعبة».
- **ترجمات المطور الجاهزة** من سيرفره تُستخدم قبل المترجم، فالصفحة اللي لها ترجمة جاهزة تطلع على طول.
- **إصلاح طيحة:** محرّك سكربتات الصفحات (QuickJS) كان فيه خطأ ذاكرة يطيّح البرنامج لما يوقف السكربت عند حدّ الوقت. حدّثناه لنسخة 0.15 مثل المطور.

### جديد
- **بطاقات المهمات في الخريطة: تختار بنفسك** من «صفحات اللعبة ← بطاقات المهمات في الخريطة»:
  - **نسخة مترجمة بجانب البطاقة** (الافتراضي، طريقة المطور): ثابتة، وبطاقة اللعبة تبقى تُقرأ.
  - **في مكان البطاقة نفسها:** الإنجليزي يختفي والعربي مكانه، بنفس ألوان البطاقة وخطها العلوي وصورها.
- **أزرار الخريطة يمين تحت صارت عربي في مكانها:** الإنجليزي ينمسح بالخريطة نفسها اللي وراه، وأيقونة اللعبة تبقى، والحروف بيضا بحافة غامقة مثل اللعبة.
- **معدل إطارات البث (PS5):** 60 أو 30. GTA VI تشتغل على 30 أصلاً، فعلى 30 الشبكة وفك الترميز يشيلون النص، وغالباً تكون الصورة أثبت إذا الشبكة مزحومة. تنعيم الحركة يحتاج 60.
- **سلاسة أكثر:** تحويل الصورة لقراءة النص صار في خيط لحاله (مثل «تحويل الصورة في خيط منفصل» عند المطور، بس عندنا دايم شغّال). قبل كان التحويل يأخذ كم ملّي ثانية من خيط الفيديو نفسه، ويأخّر الصورة اللي بعدها لحد 12 مرة بالثانية.
- **التعافي السريع بعد ضياع بيانات من الشبكة** (من «PS5»، مطفّي افتراضياً): إذا ضاعت صور في الطريق يُطلب من البلايستيشن صورة كاملة على طول، فتصفى الصورة المكسّرة أسرع. لا تفعّله إذا الشبكة تضيّع كثير، لأن الصورة الكاملة كبيرة.

## Barqawi 1.7.1 (Mac)

- The developer's 1.5.1 merged: page script 13 (the map's index, its place box and its buttons, each with its own switch), the memory's and the server's ready translations before the translator for the game's pages, icons cut to their shape.
- rquickjs 0.15 (the developer's 1.6 fix): QuickJS-ng with Array.prototype.find's double free fixed, a crash when a page script's time limit stopped it.
- Mission cards on the map: a translated copy beside the game's (default) or in the card's own place, the English hidden (`cards_in_place`).
- The map's buttons in Arabic in place, the English painted out with the map rebuilt behind it, white letters with a dark edge.
- The reading's frame converted to RGBA on a thread of its own, the latest only (the developer's threaded conversion, always on): no hitch on the video's thread up to twelve times a second.
- PS5 stream frame rate, 60 or 30 (GTA VI's own rate: half the network and decoding).
- PS5 fast recovery (off by default): a key frame asked for at once, at most every 200 ms, after frames lost on the way.
