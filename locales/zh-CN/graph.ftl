graph-title = 图谱
graph-empty = 还没有可绘制的笔记。
graph-stats =
    { $notes ->
       *[other] { $notes } 篇笔记
    }，{ $links ->
       *[other] { $links } 条链接
    }
graph-filter-orphans = 孤立笔记
graph-show-tags = 显示标签节点
graph-show-unresolved = 显示未解析的链接
graph-show-attachments = 显示附件
graph-find-node = 搜索节点
graph-force-repulsion = 斥力
graph-force-distance = 链接距离
graph-force-gravity = 引力
graph-settling = 正在布局图谱…
graph-node-degree =
    { $incoming ->
       *[other] { $incoming } 条入链
    }，{ $outgoing ->
       *[other] { $outgoing } 条出链
    }
graph-controls = 图谱设置
graph-zoom-in = 放大
graph-zoom-out = 缩小
graph-zoom-fit = 适应视图
graph-find-none = 没有匹配的节点
graph-animate = 动画
graph-animate-preparing = 正在准备回放…
graph-animate-play = 播放
graph-animate-pause = 暂停
graph-animate-end = 完整图谱
graph-animate-speed = 回放速度：{ $speed }
graph-animate-speed-half = 0.5x
graph-animate-speed-one = 1x
graph-animate-speed-two = 2x
graph-animate-speed-four = 4x
graph-alone = 没有笔记链接到这篇笔记，它也还没有链接到任何笔记。
graph-no-note = 打开一篇笔记以查看它周围的内容。
graph-all-hidden = 筛选条件隐藏了所有笔记。
graph-show-all = 全部显示
graph-open-whole = 打开完整图谱
graph-steps = 笔记周围的链接层数
graph-colors-root = 根目录
graph-colors-others = 其他
graph-group-hide = 隐藏{ $name }
graph-group-show = 显示{ $name }
graph-find-place = 第 { $at } 个，共 { $count } 个
graph-find-next = 下一个匹配项
graph-find-only = 仅显示匹配项
graph-node-links =
    { $count ->
       *[other] { $count } 条链接
    }
graph-node-tag =
    { $count ->
       *[other] 用于 { $count } 篇笔记
    }
graph-node-missing =
    { $count ->
       *[other] 该笔记尚不存在，有 { $count } 篇笔记链接到它
    }
graph-animate-time = 回放中的日期
graph-node-reveal = 在文件中显示
graph-node-create = 创建此笔记
