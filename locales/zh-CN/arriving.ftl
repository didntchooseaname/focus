# 从窗口之外来到 Focus 的内容：地址、文件和终端中的行。

arriving-bad-name = 未打开地址：{ $path } 是隐藏文件，或含有不可见的字符
arriving-too-long = 未打开地址：其内容过长
arriving-nothing-copied = 未写入：该地址要写入已复制的内容，但没有复制任何文本
arriving-new = 新笔记
arriving-changes = 此笔记已存在，将被更改
arriving-loose = { $path } 不在 Focus 已知的任何库中。请将其所在文件夹作为库打开以阅读。
arriving-missing =
    { $count ->
       *[other] 未找到 { $count } 个文件，包括 { $path }
    }
arriving-one-vault = 一个窗口只显示一个库。未打开：{ $names }

arriving-capture-empty = 没有可添加的文本
arriving-capture-too-long = 文本超过 { $size }
arriving-capture-not-text = 读取的内容不是 UTF-8 文本
arriving-capture-unread = 无法读取文本：{ $detail }
arriving-capture-no-vault = 尚未打开过任何库，或上次的库已不存在。请先在 Focus 中打开一个
arriving-capture-settings = 无法读取设置，而接收此行的笔记由设置决定：{ $detail }
arriving-capture-unanswered = 窗口没有说明是否已写入。再次添加前请先查看笔记
