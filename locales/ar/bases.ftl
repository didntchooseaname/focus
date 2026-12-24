# جداول الملاحظات، فوق طرق عرض ملف `‎.base`.

bases-view = العرض الحالي
bases-new = جدول ملاحظات جديد
bases-first-view = جدول
bases-made = أُنشئ الجدول { $name }.
bases-filter = تصفية الصفوف
bases-columns = الأعمدة
bases-count =
    { $rows ->
        [zero] لا صفوف
        [one] صف واحد
        [two] صفان
        [few] { $rows } صفوف
        [many] { $rows } صفًا
       *[other] { $rows } صف
    }
bases-making = جارٍ إعداد الجدول…
bases-empty = لا توجد ملاحظات في طريقة العرض هذه: عوامل التصفية تستبعدها كلها.
bases-none = لا يوجد صف يحتوي على هذه الكلمات.
bases-sort-up = فرز تصاعدي
bases-sort-down = فرز تنازلي
bases-sort-none = عدم الفرز حسب هذا العمود
bases-group = التجميع حسب هذا العمود
bases-earlier = نقل نحو البداية
bases-later = نقل نحو النهاية
bases-hide = إخفاء هذا العمود
bases-fit = ملاءمة العرض مع المحتوى
bases-summary = الملخص
bases-summary-none = بدون ملخص
bases-ascending = تصاعدي
bases-descending = تنازلي
bases-edit = تعديل
bases-clear = إفراغ الخلية
bases-cell-empty = فارغة
bases-cell = { $column }: { $value }
bases-unkept = تغيير هنا فقط: الملف مكتوب بطريقة لا يعدلها Focus.
bases-odd = تكتب الملاحظة هذه الخاصية على عدة أسطر. غيّرها في الملاحظة.
bases-fixed = تأتي هذه الخلية من صيغة أو من الملف نفسه. لا يمكن الكتابة فيها هنا.
bases-not-number = اكتب رقمًا، مثل 12 أو 3.5.
bases-not-date = اكتب تاريخًا، مثل 2025-06-20.
bases-not-datetime = اكتب تاريخًا ووقتًا، مثل 2025-06-20T10:30.
bases-no-day = لا يوجد يوم كهذا.
bases-no-time = لا يوجد وقت كهذا.
bases-error-row = ليس لـ { $expression } قيمة في { $path }: { $detail }
bases-error-cycle = تعتمد هذه الصيغ بعضها على بعض: { $names }
bases-error-chain = تعتمد صيغ كثيرة جدًا بعضها على بعض على التوالي.
bases-error-summary = لا يوجد في هذه القاعدة ملخص باسم { $name } الذي يطلبه { $column }.
bases-code = عرض الشيفرة
bases-open-file = فتح { $path }
bases-missing = لا توجد قاعدة باسم { $path } في الخزنة.
bases-not-rewritten = لم تتغير الملاحظة: يقول مقطعها شيئًا آخر الآن، أو أن الملاحظة للقراءة فقط.
bases-view-kind = يعرض Focus طريقة العرض هذه كجدول: لا يعرف النوع { $type }.
