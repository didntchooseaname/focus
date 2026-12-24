# 文件旁边的面板：标签、书签、任务和日历。
vault-tags-filter = 筛选标签
vault-tags-none = 没有包含这些字的标签。
vault-tags-by-use = 最常用的在前
vault-tags-search = 显示笔记
vault-tags-rename-hint =
    { $notes ->
       *[other] 按回车在 { $notes } 篇笔记中重命名它及其下级标签。按 Esc 保持不变。
    }
vault-tags-not-renamed = 标签未重命名：{ $detail }

vault-bookmark-removed = { $name } 已不再是书签
vault-bookmark-added = { $name } 已加入书签
vault-bookmark-gone = 库中已没有 { $name }。书签会保留，以备它重新出现。
vault-recent-remove = 从此列表中移除
vault-recent-removed = { $name } 已不在最近的笔记中
vault-recent-clear = 清空最近的笔记
vault-recent-cleared = 已清空最近的笔记
vault-menu-up = 上移
vault-menu-down = 下移

vault-tasks-to-do = 未完成
vault-tasks-filter = 筛选任务
vault-tasks-none = 没有包含这些字词的任务。
vault-tasks-all-done = 没有待办的任务了。
vault-tasks-none-done = 还没有已完成的任务。
vault-tasks-not-changed = 任务未更改：{ $detail }

vault-cut-links-question = 正在写入指向“{ $to }”的链接时，更改中断了
vault-cut-undo-question = 正在恢复笔记的原有文本时，更改中断了
vault-cut-texts-detail =
    { $count ->
       *[other] 还有 { $count } 篇笔记需要更改。
    }

panels-links-from-none = 还没有笔记链接到这里。在其他笔记中写 [[{ $title }]] 即可链接到此笔记。
panels-links-to-none = 此笔记还没有链接。在正文中输入 [[ 可选择笔记。
panels-links-link-all =
    { $count ->
       *[other] 链接这 { $count } 处提及
    }
panels-links-link-note = 将此笔记中的提及改为链接
panels-links-part-gone = 此笔记中已没有“{ $part }”
panels-links-linked =
    { $count ->
       *[other] { $count } 处提及已改为链接
    }
panels-links-pointed =
    { $count ->
       *[other] { $count } 个链接现在指向 { $name }
    }
panels-links-left =
    { $count ->
       *[other] { $count } 篇笔记保持原样。第一篇：{ $detail }
    }
panels-links-not-written = 链接未写入：{ $detail }
panels-links-point = 指向 { $name }
panels-links-copy-address = 复制地址
panels-links-copy-name = 复制名称

panels-info-reading = 阅读时间
panels-info-reading-minutes = { $minutes } 分钟
panels-info-tasks = 已完成任务
panels-info-tasks-done = { $done } / { $total }
panels-info-versions = 版本
panels-info-versions-off = 未保留
panels-info-copies = 冲突副本
panels-info-empty = 空

panels-broken-filter = 筛选失效链接
panels-broken-none = 没有失效链接或笔记包含这些字符。

panels-near-title = 语义相近
panels-near-below =
    { $count ->
       *[other] { $count } 篇笔记语义相近
    }
panels-model-asked = 正在向服务器请求模型…
panels-model-fetching = 正在下载模型：{ $done } / { $total }
panels-model-fetch = 用 Ollama 下载
panels-model-missing = 嵌入服务器没有模型 { $model }。使用 Ollama 时，也可以输入：ollama pull { $model }
panels-model-not-fetched = 模型 { $model } 未能下载：{ $detail }

panels-replace-start = 在上面输入要查找的内容，在下面输入替换后的内容。
panels-replace-groups = 替换为…（$1、$2）
panels-replace-in-a-row = 这里的词必须相邻。在词之间写 OR 可以分别替换每个词。
panels-replace-take = 在此处替换
panels-replace-leads = 这一行的链接会指向别处
panels-replace-leave-all = 全部排除
panels-replace-take-all = 全部选回
panels-replace-apply = 替换 { $count } 处
panels-replace-delete = 删除 { $count } 处
panels-replace-writing = 正在写入…
panels-replace-left-out = { $count } 行已排除
panels-replace-links = { $count } 行会改变链接的去向
panels-replace-kept = { $count } 处保持不变：名称、数字或日期
panels-replace-more = 这是前面的行。替换后可以看到其余的行。
panels-replace-not-done = 没有替换任何内容：{ $detail }
panels-replace-cut-question = 正在将“{ $words }”替换为“{ $with }”，但更改被中断

panels-given-attached = { $count } 个文件已放入附件。
panels-given-there =
    { $count ->
        [1] { $name } 已经在那里。
       *[other] { $count } 个已经在那里。
    }
panels-given-refused = { $name } 未复制：{ $detail }。
panels-given-others = 另有 { $count } 个也未复制。
panels-given-stopped = 已停止：{ $count } 个未复制。
panels-given-back =
    { $count ->
        [1] { $name } 已移到仓库的回收站。
       *[other] { $count } 个文件和文件夹已移到仓库的回收站。
    }
panels-given-stays =
    { $count ->
        [1] { $name } 之后有改动，予以保留。
       *[other] { $count } 个之后有改动，予以保留。
    }
panels-given-nothing = 什么都没有复制：{ $detail }
panels-given-picture = 图片
panels-given-copying = 正在复制：{ $count }（{ $size }）
panels-search-more = { $files }+ 篇笔记中有 { $count }+ 个结果
panels-search-unread = 部分笔记未读取。请缩小搜索范围。
