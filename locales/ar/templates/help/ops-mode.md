# وضع Ops

يحفظ وضع Ops سجلات اختبار اختراق أو مختبر أو اختبار شهادة. فعّله من الإعدادات، قسم Ops. للعودة إلى [[index|المساعدة]].

كل شيء في ملاحظات عادية داخل خزنتك، ويقرؤها Obsidian أيضًا.

## مهمة على القرص

```text
<vault>/<engagements>/<name>/
  README.md                  kind, status, dates, scope, variables
  Journal.md                 one line for each entry
  Hosts/<host>.md            address, name, system, status, services
  Findings/<id>-<title>.md   severity, CVSS, status, what it touches
  Loot/Credentials.md        table of the credentials
  Checklist.md               boxes to check, by phase
  Evidence/                  screenshots
  Report.md                  made from the rest
```

## ما يقدمه

| الجزء | وظيفته |
|---|---|
| المهمة | تُنشأ من نوع (خارجي، داخلي، ويب، الفريق الأحمر، مختبر، اختبار)، مع نطاقها وموعدها النهائي |
| الهدف والمتغيرات | `RHOST` و`LHOST` و`DOMAIN` وغيرها: تعرض كتل الشيفرة في ملاحظاتك قيمها وتنسخها |
| السجل | سطر واحد من لوحة المفاتيح بـ Ctrl Shift J، مع الوقت والهدف |
| الأجهزة | جدول، واستيراد نتائج nmap، وملاحظة لكل جهاز |
| الاكتشافات | مرتبة بحسب الخطورة، مع حاسبة CVSS وتقنيات ATT&CK |
| بيانات الاعتماد | محجوبة إلى أن تُظهرها، وتُنسخ دون إظهارها |
| الأوامر | من كتل الشيفرة في ملاحظاتك أنت، يُعثر عليها ببضعة حروف، والقيم في أماكنها |
| التقرير | ملاحظة تُبنى من المهمة، وتُصدَّر إلى PDF أو HTML أو SysReptor |

## مراحل قائمة التحقق

```mermaid
flowchart LR
  A[تحديد النطاق] --> B[الجمع]
  B --> C[التحليل]
  C --> D[الأدلة]
  D --> E[التنظيف]
  E --> F[المراجعة الختامية]
```

> [!warning] بيانات الاعتماد مكتوبة بنص صريح في الملاحظات
> أبقِ الخزنة على قرص مشفّر، واقرأ [[connect-an-agent|ربط وكيل]] قبل أن تسمح لأداة بقراءتها. يتلقاها المساعد محجوبة: انظر [[ai-and-privacy|الذكاء الاصطناعي والخصوصية]].
