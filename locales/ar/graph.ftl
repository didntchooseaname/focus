graph-title = الرسم البياني
graph-empty = لا توجد ملاحظات للرسم بعد.
graph-stats =
    { $notes ->
        [zero] لا ملاحظات
        [one] ملاحظة واحدة
        [two] ملاحظتان
        [few] { $notes } ملاحظات
        [many] { $notes } ملاحظة
       *[other] { $notes } ملاحظة
    }، { $links ->
        [zero] لا روابط
        [one] رابط واحد
        [two] رابطان
        [few] { $links } روابط
        [many] { $links } رابطًا
       *[other] { $links } رابطًا
    }
graph-filter-orphans = الملاحظات اليتيمة
graph-show-tags = إظهار عقد الوسوم
graph-show-unresolved = إظهار الروابط غير المحلولة
graph-show-attachments = إظهار المرفقات
graph-find-node = البحث عن عقدة
graph-force-repulsion = التنافر
graph-force-distance = مسافة الرابط
graph-force-gravity = الجاذبية
graph-settling = جارٍ تخطيط الرسم البياني…
graph-node-degree =
    { $incoming ->
        [zero] لا روابط واردة
        [one] رابط وارد واحد
        [two] رابطان واردان
        [few] { $incoming } روابط واردة
        [many] { $incoming } رابطًا واردًا
       *[other] { $incoming } رابطًا واردًا
    }، { $outgoing ->
        [zero] لا روابط صادرة
        [one] رابط صادر واحد
        [two] رابطان صادران
        [few] { $outgoing } روابط صادرة
        [many] { $outgoing } رابطًا صادرًا
       *[other] { $outgoing } رابطًا صادرًا
    }
graph-controls = إعدادات الرسم البياني
graph-zoom-in = تكبير
graph-zoom-out = تصغير
graph-zoom-fit = عرض الكل
graph-find-none = لا توجد عقدة مطابقة
graph-animate = تحريك
graph-animate-preparing = جارٍ تحضير الإعادة…
graph-animate-play = تشغيل
graph-animate-pause = إيقاف مؤقت
graph-animate-end = الرسم البياني كاملًا
graph-animate-speed = سرعة إعادة العرض: { $speed }
graph-animate-speed-half = 0.5x
graph-animate-speed-one = 1x
graph-animate-speed-two = 2x
graph-animate-speed-four = 4x
graph-alone = لا توجد ملاحظة ترتبط بهذه الملاحظة، وهي لا ترتبط بشيء بعد.
graph-no-note = افتح ملاحظة لترى ما حولها.
graph-all-hidden = المرشحات تخفي كل الملاحظات.
graph-show-all = إظهار الكل
graph-open-whole = فتح الرسم البياني كاملًا
graph-steps = الروابط حول الملاحظة
graph-colors-root = في الجذر
graph-colors-others = أخرى
graph-group-hide = إخفاء { $name }
graph-group-show = إظهار { $name }
graph-find-place = { $at } من { $count }
graph-find-next = النتيجة التالية
graph-find-only = إظهار النتائج فقط
graph-node-links =
    { $count ->
        [zero] لا روابط
        [one] رابط واحد
        [two] رابطان
        [few] { $count } روابط
        [many] { $count } رابطًا
       *[other] { $count } رابط
    }
graph-node-tag =
    { $count ->
        [zero] على لا ملاحظة
        [one] على ملاحظة واحدة
        [two] على ملاحظتين
        [few] على { $count } ملاحظات
        [many] على { $count } ملاحظة
       *[other] على { $count } ملاحظة
    }
graph-node-missing =
    { $count ->
        [zero] هذه الملاحظة غير موجودة بعد
        [one] هذه الملاحظة غير موجودة بعد، وترتبط بها ملاحظة واحدة
        [two] هذه الملاحظة غير موجودة بعد، وترتبط بها ملاحظتان
        [few] هذه الملاحظة غير موجودة بعد، وترتبط بها { $count } ملاحظات
        [many] هذه الملاحظة غير موجودة بعد، وترتبط بها { $count } ملاحظة
       *[other] هذه الملاحظة غير موجودة بعد، وترتبط بها { $count } ملاحظة
    }
graph-animate-time = التاريخ في الإعادة
graph-node-reveal = إظهار في الملفات
graph-node-create = إنشاء هذه الملاحظة
