history-title = إصدارات { $note }
history-close = إغلاق
history-loading = جارٍ قراءة الإصدارات…
history-empty = لا توجد إصدارات لهذه الملاحظة بعد
history-empty-hint = يحتفظ Focus بالمحتوى الذي تستبدله عملية كتابة، مرة كل 5 دقائق على الأكثر. عدّل الملاحظة ثم عد إلى هنا.
history-off-hint = السجل متوقف. شغّله من الإعدادات، قسم الملفات والروابط.
history-kind-edit = تعديل
history-kind-bulk = تغيير في عدة ملاحظات
history-kind-restore = قبل الاستعادة
history-kind-external = كتبه برنامج آخر
history-kind-unsaved = نصك غير المحفوظ
history-kind-reload = قبل إعادة التحميل من القرص
history-kind-sync = قبل أن تستبدلها المزامنة
history-copy-syncthing = نسخة تعارض من Syncthing
history-copy-syncthing-device = نسخة تعارض من Syncthing، الجهاز { $device }
history-copy-obsidian = نسخة تعارض من Obsidian Sync
history-copy-obsidian-device = نسخة تعارض من Obsidian Sync، { $device }
history-copy-sync = نسخة تعارض من مزامنة Focus
history-copy-sync-device = نسخة تعارض من مزامنة Focus، كُتبت على { $device }
history-tab-changes = التغييرات
history-tab-rendered = المعروض
history-same = هذا الإصدار مطابق للنص الحالي.
history-copy-same = هذه النسخة مطابقة للنص الحالي.
history-count-added = مضاف
history-count-removed = محذوف
history-copy = نسخ
history-restore = استعادة
history-copied = تم نسخ الإصدار
history-restored = تمت استعادة الإصدار
history-delete-copy = حذف النسخة
history-copy-text-copied = تم نسخ نص النسخة
history-copy-restored = تمت استعادة النسخة
history-copy-deleted = تم حذف النسخة
history-folded =
    { $count ->
        [zero] لا أسطر دون تغيير
        [one] سطر واحد دون تغيير
        [two] سطران دون تغيير
        [few] { $count } أسطر دون تغيير
        [many] { $count } سطرًا دون تغيير
       *[other] { $count } سطر دون تغيير
    }
history-error-unavailable = سجل هذه الخزنة غير متاح. أعد تشغيل Focus أو تحقق من مجلد البيانات.
history-error-unknown-note = لم تعد الملاحظة في الخزنة.
history-error-gone = لم يعد هذا الإصدار موجودًا. أُعيد تحميل القائمة.
history-error-damaged = النسخة المخزنة من هذا الإصدار تالفة ولا يمكن قراءتها.
history-error-io = تعذّرت قراءة السجل أو الكتابة فيه ({ $path }). تحقق من أذوناته.
history-error-conflict = تغيّرت الملاحظة على القرص. أُعيد تحميل القائمة والتغييرات: راجعها ثم استعد من جديد.
history-error-other = تعذّرت كتابة الملاحظة: { $detail }
history-merge-trash-offer = حُفظت الملاحظة. هل تنقل نسخة التعارض إلى سلة المهملات؟
history-merge-keep = الإبقاء على النسخة
history-merge-trash = نقلها إلى سلة المهملات
history-yesterday = أمس
history-chosen =
    { $count ->
        [zero] لم يُختر أي تغيير من { $total }
        [one] اختير تغيير واحد من { $total }
        [two] اختير تغييران من { $total }
        [few] اختيرت { $count } تغييرات من { $total }
        [many] اختير { $count } تغييرًا من { $total }
       *[other] اختير { $count } تغيير من { $total }
    }
history-restore-chosen =
    { $count ->
        [zero] لا تغيير للاستعادة
        [one] استعادة تغيير واحد
        [two] استعادة تغييرين
        [few] استعادة { $count } تغييرات
        [many] استعادة { $count } تغييرًا
       *[other] استعادة { $count } تغيير
    }
history-choose-none = إلغاء الاختيار
history-choose-change = أخذ هذا التغيير
history-both-kept = الاثنان محفوظان
history-keys = اليسار واليمين: القائمة أو التغييرات. المسافة: أخذ تغيير واحد. B: الإبقاء على الاثنين. Enter: استعادة.
