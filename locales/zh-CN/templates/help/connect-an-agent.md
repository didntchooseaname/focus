# 连接代理

Claude Code 等代理可以搜索和读取你的库，在你允许时还可以修改它。代理通过 Model Context Protocol 与 `focus-mcp` 通信，这个程序随 Focus 一起提供。返回 [[index|帮助]]。

```mermaid
flowchart LR
  A[代理] --> B[focus-mcp]
  B --> C[库]
  B --> D[Focus 窗口（打开时）]
```

## 声明方法

“设置”的“AI”分区中有适用于当前库的命令，并有按钮可以复制。对 Claude Code 来说，大致如下：

```text
claude mcp add --transport stdio --scope user focus -- focus-mcp --vault "$HOME/notes"
claude mcp list
```

## 只读，或允许修改

| 命令 | 代理可以 |
|---|---|
| `focus-mcp --vault <path>` | 搜索和读取 |
| `focus-mcp --vault <path> --write` | 还可以新建、修改、重命名和丢弃笔记 |

> [!warning] 使用 `--write` 时，Focus 不会询问
> 唯一的询问来自你的代理在使用工具之前的确认。请只把它交给你愿意让其写入库的代理，并保留一份库的备份。

## 离开本机的内容

代理读取的内容会发送给代理的服务商，并受其条款约束。项目中的密码和哈希会被遮盖，除非命令带有 `--reveal-secrets`。绝不能外传的笔记，不应放在代理能读取的库中。

## 在窗口中

Focus 打开时，代理可以询问当前显示的是哪篇笔记、打开笔记、搜索，并在你信任的库中于光标处插入文字。底部的状态栏会提示有代理来过。可以在“设置”的“AI”分区中关闭这一功能。
