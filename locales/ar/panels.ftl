# لوحات الخزنة بجانب الملفات: الوسوم والإشارات والمهام والتقويم.
vault-tags-filter = تصفية الوسوم
vault-tags-none = لا وسم فيه هذه الأحرف.
vault-tags-by-use = الأكثر استخدامًا أولًا
vault-tags-search = عرض الملاحظات
vault-tags-rename-hint =
    { $notes ->
        [zero] لا ملاحظة فيها هذا الوسم.
        [one] يعيد Enter تسميته في ملاحظة واحدة مع الوسوم التي تحته. يتركه Esc.
        [two] يعيد Enter تسميته في ملاحظتين مع الوسوم التي تحته. يتركه Esc.
        [few] يعيد Enter تسميته في { $notes } ملاحظات مع الوسوم التي تحته. يتركه Esc.
        [many] يعيد Enter تسميته في { $notes } ملاحظة مع الوسوم التي تحته. يتركه Esc.
       *[other] يعيد Enter تسميته في { $notes } ملاحظة مع الوسوم التي تحته. يتركه Esc.
    }
vault-tags-not-renamed = لم تتغير تسمية الوسم: { $detail }

vault-bookmark-removed = لم تعد { $name } في الإشارات المرجعية
vault-bookmark-added = أصبحت { $name } إشارة مرجعية
vault-bookmark-gone = لم تعد { $name } موجودة في الخزنة. تبقى إشارتها المرجعية تحسبًا لعودتها.
vault-recent-remove = الإزالة من هذه القائمة
vault-recent-removed = لم تعد { $name } في الملاحظات الأخيرة
vault-recent-clear = مسح الملاحظات الأخيرة
vault-recent-cleared = تم مسح الملاحظات الأخيرة
vault-menu-up = نقل إلى الأعلى
vault-menu-down = نقل إلى الأسفل

vault-tasks-to-do = مفتوحة
vault-tasks-filter = تصفية المهام
vault-tasks-none = لا مهمة تحتوي على هذه الكلمات.
vault-tasks-all-done = لم يبق شيء لإنجازه.
vault-tasks-none-done = لم تُنجز أي مهمة بعد.
vault-tasks-not-changed = لم تتغير المهمة: { $detail }

vault-cut-links-question = كانت روابط إلى «{ $to }» قيد الكتابة، وانقطع التغيير
vault-cut-undo-question = كانت ملاحظات تستعيد نصها القديم، وانقطع التغيير
vault-cut-texts-detail =
    { $count ->
        [zero] لم تبق ملاحظة للتغيير.
        [one] بقيت ملاحظة واحدة للتغيير.
        [two] بقيت ملاحظتان للتغيير.
        [few] بقيت { $count } ملاحظات للتغيير.
        [many] بقيت { $count } ملاحظة للتغيير.
       *[other] بقيت { $count } ملاحظة للتغيير.
    }

panels-links-from-none = لا توجد ملاحظة ترتبط بهذه بعد. اكتب [[{ $title }]] في ملاحظة أخرى للربط بها.
panels-links-to-none = لا ترتبط هذه الملاحظة بشيء بعد. اكتب [[ في نصها لاختيار ملاحظة.
panels-links-link-all =
    { $count ->
        [zero] لا إشارات للربط
        [one] ربط الإشارة
        [two] ربط الإشارتين
        [few] ربط { $count } إشارات
        [many] ربط { $count } إشارة
       *[other] ربط { $count } إشارة
    }
panels-links-link-note = تحويل إشارات هذه الملاحظة إلى روابط
panels-links-part-gone = لم يعد «{ $part }» في هذه الملاحظة
panels-links-linked =
    { $count ->
        [zero] لم تصبح أي إشارة رابطًا
        [one] أصبحت إشارة واحدة رابطًا
        [two] أصبحت إشارتان رابطين
        [few] أصبحت { $count } إشارات روابط
        [many] أصبحت { $count } إشارة روابط
       *[other] أصبحت { $count } إشارة روابط
    }
panels-links-pointed =
    { $count ->
        [zero] لا يؤدي أي رابط إلى { $name }
        [one] يؤدي رابط واحد الآن إلى { $name }
        [two] يؤدي رابطان الآن إلى { $name }
        [few] تؤدي { $count } روابط الآن إلى { $name }
        [many] يؤدي { $count } رابطًا الآن إلى { $name }
       *[other] يؤدي { $count } رابط الآن إلى { $name }
    }
panels-links-left =
    { $count ->
        [zero] لم تُترك أي ملاحظة. { $detail }
        [one] بقيت ملاحظة واحدة كما كانت. { $detail }
        [two] بقيت ملاحظتان كما كانتا. الأولى: { $detail }
        [few] بقيت { $count } ملاحظات كما كانت. الأولى: { $detail }
        [many] بقيت { $count } ملاحظة كما كانت. الأولى: { $detail }
       *[other] بقيت { $count } ملاحظة كما كانت. الأولى: { $detail }
    }
panels-links-not-written = لم تُكتب الروابط: { $detail }
panels-links-point = التوجيه إلى { $name }
panels-links-copy-address = نسخ العنوان
panels-links-copy-name = نسخ الاسم

panels-info-reading = مدة القراءة
panels-info-reading-minutes = { $minutes } د
panels-info-tasks = المهام المنجزة
panels-info-tasks-done = { $done } من { $total }
panels-info-versions = الإصدارات
panels-info-versions-off = لا تُحفظ
panels-info-copies = نسخ متعارضة
panels-info-empty = فارغ

panels-broken-filter = تصفية الروابط المعطلة
panels-broken-none = لا يوجد رابط معطل أو ملاحظة بهذه الأحرف.

panels-near-title = قريبة في المعنى
panels-near-below =
    { $count ->
        [zero] لا ملاحظات قريبة في المعنى
        [one] ملاحظة واحدة قريبة في المعنى
        [two] ملاحظتان قريبتان في المعنى
        [few] { $count } ملاحظات قريبة في المعنى
        [many] { $count } ملاحظة قريبة في المعنى
       *[other] { $count } ملاحظة قريبة في المعنى
    }
panels-model-asked = يُطلب النموذج من الخادم…
panels-model-fetching = تنزيل النموذج: { $done } من { $total }
panels-model-fetch = تنزيله عبر Ollama
panels-model-missing = ليس لدى خادم التضمين النموذج { $model }. مع Ollama يمكنك أيضًا كتابة: ollama pull { $model }
panels-model-not-fetched = لم يُنزَّل النموذج { $model }: { $detail }

panels-replace-start = اكتب ما تبحث عنه في الأعلى، وما يحل محله تحته.
panels-replace-groups = استبدال بـ… (‎$1‎، ‎$2‎)
panels-replace-in-a-row = يجب أن تتتابع الكلمات هنا. اكتب OR بينها لاستبدال كل واحدة.
panels-replace-take = استبدال هنا
panels-replace-leads = سيقود رابط في هذا السطر إلى مكان آخر
panels-replace-leave-all = استبعاد الكل
panels-replace-take-all = استرجاع الكل
panels-replace-apply = استبدال { $count }
panels-replace-delete = حذف { $count }
panels-replace-writing = جارٍ الكتابة…
panels-replace-left-out =
    { $count ->
        [zero] لا سطر مستبعد
        [one] سطر واحد مستبعد
        [two] سطران مستبعدان
        [few] { $count } أسطر مستبعدة
        [many] { $count } سطرًا مستبعدًا
       *[other] { $count } سطر مستبعد
    }
panels-replace-links =
    { $count ->
        [zero] لا سطر يغيّر وجهة رابط
        [one] سطر واحد يغيّر وجهة رابط
        [two] سطران يغيّران وجهة رابط
        [few] { $count } أسطر تغيّر وجهة رابط
        [many] { $count } سطرًا يغيّر وجهة رابط
       *[other] { $count } سطر يغيّر وجهة رابط
    }
panels-replace-kept =
    { $count ->
        [zero] لا شيء يبقى كما هو
        [one] تطابق واحد يبقى: اسم أو رقم أو تاريخ
        [two] تطابقان يبقيان: أسماء أو أرقام أو تواريخ
        [few] { $count } تطابقات تبقى: أسماء وأرقام وتواريخ
        [many] { $count } تطابقًا يبقى: أسماء وأرقام وتواريخ
       *[other] { $count } تطابق يبقى: أسماء وأرقام وتواريخ
    }
panels-replace-more = هذه هي الأسطر الأولى. استبدلها لترى الباقي.
panels-replace-not-done = لم يُستبدل شيء: { $detail }
panels-replace-cut-question = كان يجري استبدال «{ $words }» بـ«{ $with }»، وانقطع التغيير

panels-given-attached =
    { $count ->
        [zero] لا مرفق جديد.
        [one] ملف واحد مع المرفقات الآن.
        [two] ملفان مع المرفقات الآن.
        [few] { $count } ملفات مع المرفقات الآن.
        [many] { $count } ملفًا مع المرفقات الآن.
       *[other] { $count } ملف مع المرفقات الآن.
    }
panels-given-there =
    { $count ->
        [zero] لا شيء كان موجودًا.
        [one] { $name } موجود هناك من قبل.
        [two] عنصران موجودان هناك من قبل.
        [few] { $count } عناصر موجودة هناك من قبل.
        [many] { $count } عنصرًا موجودًا هناك من قبل.
       *[other] { $count } عنصر موجود هناك من قبل.
    }
panels-given-refused = لم يُنسخ { $name }: { $detail }.
panels-given-others =
    { $count ->
        [zero] نُسخ كل ما عداه.
        [one] ولم يُنسخ عنصر آخر أيضًا.
        [two] ولم يُنسخ عنصران آخران أيضًا.
        [few] ولم تُنسخ { $count } عناصر أخرى أيضًا.
        [many] ولم يُنسخ { $count } عنصرًا آخر أيضًا.
       *[other] ولم يُنسخ { $count } عنصر آخر أيضًا.
    }
panels-given-stopped =
    { $count ->
        [zero] توقف النسخ.
        [one] توقف النسخ: لم يُنسخ عنصر واحد.
        [two] توقف النسخ: لم يُنسخ عنصران.
        [few] توقف النسخ: لم تُنسخ { $count } عناصر.
        [many] توقف النسخ: لم يُنسخ { $count } عنصرًا.
       *[other] توقف النسخ: لم يُنسخ { $count } عنصر.
    }
panels-given-back =
    { $count ->
        [zero] لا شيء في سلة محذوفات الخزنة.
        [one] { $name } في سلة محذوفات الخزنة.
        [two] عنصران في سلة محذوفات الخزنة.
        [few] { $count } عناصر في سلة محذوفات الخزنة.
        [many] { $count } عنصرًا في سلة محذوفات الخزنة.
       *[other] { $count } عنصر في سلة محذوفات الخزنة.
    }
panels-given-stays =
    { $count ->
        [zero] لم يبقَ شيء مكانه.
        [one] تغيّر { $name } منذ ذلك، فبقي مكانه.
        [two] تغيّر عنصران منذ ذلك، فبقيا مكانهما.
        [few] تغيّرت { $count } عناصر منذ ذلك، فبقيت مكانها.
        [many] تغيّر { $count } عنصرًا منذ ذلك، فبقي مكانه.
       *[other] تغيّر { $count } عنصر منذ ذلك، فبقي مكانه.
    }
panels-given-nothing = لم يُنسخ شيء: { $detail }
panels-given-picture = الصورة
panels-given-copying = جارٍ النسخ: { $count } ({ $size })
panels-search-more = { $count }+ في { $files }+ ملاحظة
panels-search-unread = لم تُقرأ بعض الملاحظات. ضيّق البحث.
