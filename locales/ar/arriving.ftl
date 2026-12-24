# ما يصل إلى Focus من خارج نافذته: العناوين والملفات وأسطر الطرفية.

arriving-bad-name = لم يُتبع العنوان: { $path } مخفي، أو يحتوي على محارف لا تظهر
arriving-too-long = لم يُتبع العنوان: ما يحمله طويل جدًا
arriving-nothing-copied = لم يُكتب شيء: يطلب العنوان النص المنسوخ، ولا يوجد نص منسوخ
arriving-new = ملاحظة جديدة
arriving-changes = هذه الملاحظة موجودة وستتغيّر
arriving-loose = { $path } ليس في أي خزنة يعرفها Focus. افتح مجلده كخزنة لقراءته.
arriving-missing =
    { $count ->
        [zero] لم يُعثر على أي ملف: { $path }
        [one] غير موجود: { $path }
        [two] لم يُعثر على ملفين، منهما { $path }
        [few] لم يُعثر على { $count } ملفات، منها { $path }
        [many] لم يُعثر على { $count } ملفًا، منها { $path }
       *[other] لم يُعثر على { $count } ملف، منها { $path }
    }
arriving-one-vault = تعرض النافذة خزنة واحدة. لم تُفتح: { $names }

arriving-capture-empty = لا يوجد نص لإضافته
arriving-capture-too-long = النص أطول من { $size }
arriving-capture-not-text = ما قُرئ ليس نصًا بترميز UTF-8
arriving-capture-unread = تعذرت قراءة النص: { $detail }
arriving-capture-no-vault = لم تُفتح أي خزنة بعد، أو اختفت الأخيرة. افتح واحدة في Focus أولًا
arriving-capture-settings = تتعذر قراءة الإعدادات، وهي التي تحدد الملاحظة التي تستقبل السطر: { $detail }
arriving-capture-unanswered = لم تذكر النافذة هل كتبته. انظر في الملاحظة قبل إضافته مرة أخرى
