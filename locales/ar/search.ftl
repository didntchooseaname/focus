search-placeholder = البحث في الخزنة
search-searching = جارٍ البحث…
search-no-results = لا توجد نتائج
search-results-count =
    { $count ->
        [zero] لا نتائج في { $files ->
            [zero] لا ملاحظات
            [one] ملاحظة واحدة
            [two] ملاحظتان
            [few] { $files } ملاحظات
            [many] { $files } ملاحظة
           *[other] { $files } ملاحظة
        }
        [one] نتيجة واحدة في { $files ->
            [zero] لا ملاحظات
            [one] ملاحظة واحدة
            [two] ملاحظتان
            [few] { $files } ملاحظات
            [many] { $files } ملاحظة
           *[other] { $files } ملاحظة
        }
        [two] نتيجتان في { $files ->
            [zero] لا ملاحظات
            [one] ملاحظة واحدة
            [two] ملاحظتان
            [few] { $files } ملاحظات
            [many] { $files } ملاحظة
           *[other] { $files } ملاحظة
        }
        [few] { $count } نتائج في { $files ->
            [zero] لا ملاحظات
            [one] ملاحظة واحدة
            [two] ملاحظتان
            [few] { $files } ملاحظات
            [many] { $files } ملاحظة
           *[other] { $files } ملاحظة
        }
        [many] { $count } نتيجة في { $files ->
            [zero] لا ملاحظات
            [one] ملاحظة واحدة
            [two] ملاحظتان
            [few] { $files } ملاحظات
            [many] { $files } ملاحظة
           *[other] { $files } ملاحظة
        }
   *[other] { $count } نتيجة في { $files ->
            [zero] لا ملاحظات
            [one] ملاحظة واحدة
            [two] ملاحظتان
            [few] { $files } ملاحظات
            [many] { $files } ملاحظة
           *[other] { $files } ملاحظة
        }
    }
search-results-truncated = قُطعت النتائج عند { $limit } ملاحظة. ضيّق الاستعلام.
search-option-case = مطابقة حالة الأحرف
search-option-word = كلمة كاملة
search-option-regex = تعبير نمطي
search-sort-relevance = الصلة
search-sort-path = المسار
search-sort-newest = الأحدث أولًا
search-sort-oldest = الأقدم أولًا
search-tags-empty = لا توجد وسوم في هذه الخزنة.
search-empty-title = ابحث في ملاحظاتك
search-empty-hint = اكتب كلمات أو عبارة بين علامتي اقتباس. تُضيّق عوامل مثل tag:‎ وpath:‎ نطاق البحث.
search-none-hint = جرّب كلمات أقل، أو عطّل مطابقة الحالة والكلمة الكاملة.
search-clear = مسح البحث
search-hint-open = فتح
search-meant = هل تقصد «{ $words }»؟
search-ask = اسأل المساعد عن «{ $words }»
search-diag-unclosed-quote = علامة اقتباس غير مغلقة
search-diag-invalid-regex = تعبير نمطي غير صالح: { $detail }
search-diag-unknown-operator = معامل غير معروف { $name }: يُبحث عنه كنص
search-diag-missing-value = { $operator } يحتاج إلى قيمة
search-diag-unclosed-parenthesis = قوس غير مغلق
search-replace-toggle = استبدال في الخزنة كلها
search-replace-placeholder = استبدال بـ
search-replace-reading = جارٍ قراءة الملاحظات…
search-replace-summary =
    { $lines ->
        [zero] لا أسطر للتعديل، عدد الملاحظات: { $files }
        [one] سطر واحد للتعديل، عدد الملاحظات: { $files }
        [two] سطران للتعديل، عدد الملاحظات: { $files }
        [few] { $lines } أسطر للتعديل، عدد الملاحظات: { $files }
        [many] { $lines } سطرًا للتعديل، عدد الملاحظات: { $files }
       *[other] { $lines } سطر للتعديل، عدد الملاحظات: { $files }
    }
search-replace-no-terms = لا يحتوي الاستعلام على نص للاستبدال.
search-replace-done =
    { $count ->
        [zero] لم يتم أي استبدال
        [one] تم استبدال تكرار واحد، عدد الملاحظات: { $files }
        [two] تم استبدال تكرارين، عدد الملاحظات: { $files }
        [few] تم استبدال { $count } تكرارات، عدد الملاحظات: { $files }
        [many] تم استبدال { $count } تكرارًا، عدد الملاحظات: { $files }
       *[other] تم استبدال { $count } تكرار، عدد الملاحظات: { $files }
    }
search-meaning-empty-title = البحث بالمعنى
search-meaning-ai-off-hint = ميزات الذكاء الاصطناعي معطّلة في الإعدادات › الذكاء الاصطناعي. يحتاج البحث بالمعنى إلى تفعيلها، مع مفتاحه الخاص في الإعدادات › البحث.
search-meaning-not-local-hint = العنوان { $address } ليس على هذا الحاسوب. أدخل عنوانًا محليًا مثل http://127.0.0.1:11434/v1، أو اختر خدمة على الإنترنت، في الإعدادات › البحث.
search-meaning-goes-to = يُرسَل ما تبحث عنه أيضًا إلى { $service }
search-meaning-ask = عرض السؤال
search-meaning-trust = عرض ما وُجد
search-meaning-not-sealed = العنوان { $address } لا يبدأ بـ https، لذلك لا يُرسَل إليه شيء.
search-meaning-unfinished = تحتاج الخدمة الأخرى إلى عنوان واسم نموذج. أدخلهما في الإعدادات › البحث.
search-meaning-untrusted = لا يصل إلى { $service } شيء من هذه الخزنة حتى تثق بها.
search-meaning-unasked = لا يُرسَل شيء إلى { $service } قبل موافقتك على هذه الخزنة.
search-meaning-declined = رفضتَ { $service }: لا يُرسَل إليها شيء من هذه الخزنة.
search-meaning-waiting = تطلب { $service } الانتظار { $wait }: فُهرست { $done } من { $total } ملاحظة
search-meaning-spent = نفدت كلمات اليوم لـ { $service }. فُهرست { $done } من { $total } ملاحظة، ويتابَع الباقي غدًا.
search-meaning-question-spent = نفدت كلمات اليوم لـ { $service }، لذلك لم يُرسَل هذا البحث.
search-meaning-offline = لا تجيب { $service }. تحقّق من الشبكة.
search-meaning-no-key = لا يوجد مفتاح لـ { $service }. اكتبه في الإعدادات › البحث.
search-meaning-key-refused = رفضت { $service } المفتاح.
search-meaning-no-credit = نفد رصيد الحساب لدى { $service }.
search-meaning-busy = لدى { $service } طلبات كثيرة جدًا الآن.
search-meaning-unknown-model = لا يوجد النموذج { $model } لدى { $service }.
search-meaning-secrets-unread = تعذّرت قراءة أسرار المهام، لذلك لا يُرسَل شيء.
search-meaning-words-go-on = يستمر البحث بالكلمات.
search-meaning-open-settings = فتح الإعدادات
search-meaning-loading = جارٍ قراءة فهرس المعاني…
search-meaning-indexing = جارٍ الفهرسة للبحث بالمعنى: { $done } من { $total } ملاحظة
search-meaning-unreachable = لا يجيب خادم التضمين على العنوان { $address }. شغّل Ollama أو LM Studio أو llama.cpp مع النموذج { $model }، أو غيّر العنوان في الإعدادات › البحث.
search-meaning-refused = رفض خادم التضمين الطلب: { $detail }
search-meaning-unreadable = تعذّرت قراءة رد خادم التضمين: { $detail }
search-meaning-retry = إعادة المحاولة
search-meaning-similarity = التشابه بين الاستعلام وأقرب مقطع، من 0 إلى 1
search-consent-title = إرسال نص ملاحظاتك إلى { $service }؟
search-consent-detail = ستتلقى الخدمة على العنوان { $address } نص هذه الخزنة. الملاحظات: { $notes }. الكلمات: نحو { $words }. ثم تتلقى كل مقطع يتغير وما تبحث عنه. يخفي Focus الأسرار التي يتعرف عليها. تبقى المهام والملاحظات المخفية والمجلدات المستثناة هنا. قد تفرض الخدمة رسومًا عليك.
search-consent-yes = إرسال النص
search-consent-no = عدم إرسال شيء
