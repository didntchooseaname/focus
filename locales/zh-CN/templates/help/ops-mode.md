# Ops 模式

Ops 模式用于记录渗透测试、实验环境或考试。在“设置”的“Ops”分区中启用。返回 [[index|帮助]]。

所有内容都是库中的普通笔记，Obsidian 也能读取。

## 磁盘上的项目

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

## 提供的功能

| 部分 | 作用 |
|---|---|
| 项目 | 按类型创建（外部、内部、Web、红队、实验环境、考试），带有范围和截止时间 |
| 目标与变量 | `RHOST`、`LHOST`、`DOMAIN` 等：笔记中的代码块会显示它们的值，并可连同值一起复制 |
| 日志 | 用 Ctrl Shift J 从键盘写入一行，带有时间和目标 |
| 主机 | 一个表格，可导入 nmap 结果，每台主机一篇笔记 |
| 发现项 | 按严重程度排序，带有 CVSS 计算器和 ATT&CK 技术 |
| 凭据 | 在你选择显示之前一直遮盖，无需显示即可复制 |
| 命令 | 来自你自己笔记中的代码块，输入几个字母即可找到，并已填入变量的值 |
| 报告 | 由项目生成的一篇笔记，可导出为 PDF、HTML 或导出到 SysReptor |

## 检查清单的阶段

```mermaid
flowchart LR
  A[范围界定] --> B[信息收集]
  B --> C[分析]
  C --> D[证据]
  D --> E[清理]
  E --> F[复盘]
```

> [!warning] 凭据以明文存放在笔记中
> 请把库放在加密磁盘上，并在让工具读取之前阅读[[connect-an-agent|连接代理]]。助手收到的凭据是遮盖过的：见 [[ai-and-privacy|AI 与隐私]]。
