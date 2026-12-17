---
tags: [pdf, export]
status: draft
---

# Overview

A paragraph with **bold words**, *italic words*, ***both at once***, `inline code`, ~~struck text~~, ==highlighted text== and a [clickable link](https://example.org/focus-pdf). An automatic link: <https://example.com/auto>. A jump to [[#Tables]] and a footnote[^first]. A #tag sits here too.

Le français garde ses accents : élève, garçon, où, déjà, Noël, cœur.

## Lists

- First bullet with enough words to wrap onto a second line when the page is narrow enough to need it, which it is.
- Second bullet
    - Nested bullet
        - Deeper bullet
- Third bullet

1. First step
2. Second step
    1. Nested step
3. Third step

- [ ] An open task
- [x] A finished task
- [ ] A task with a nested list
    - Its child

## Quotes and callouts

> A block quote that carries a thought across one or two lines of text in the export.

> [!warning] Mind the gap
> The callout body, with **bold** text inside.

> [!tip]
> A callout without a title takes the name of its kind.

## Code

```rust
fn main() {
    let message = "a string long enough to wrap inside the code block because it goes on and on and on without stopping";
    println!("{message}");
}
```

```
plain text block without a language
```

## Images

![[images/chart.png]]

![A photo](images/photo.jpg)

An inline picture ![dot](images/dot.png) sits in this sentence.

---

## Other scripts

مرحبا بالعالم، هذا نص عربي في ملف PDF.

这是中文文本，用来检查导出。

Emoji: 🙂 ✅

## Tables

| Host | Port | Service | Notes |
|:-----|-----:|:-------:|-------|
| 10.0.0.1 | 22 | ssh | OpenSSH with a long note that wraps inside its cell when the column is narrow |
| 10.0.0.2 | 80 | http | nginx |
| 10.0.0.3 | 443 | https | nginx |
| 10.0.0.4 | 445 | smb | Samba |
| 10.0.0.5 | 3389 | rdp | Windows |
| 10.0.0.6 | 5985 | winrm | Windows |
| 10.0.0.7 | 8080 | http | Tomcat |
| 10.0.0.8 | 8443 | https | Tomcat |
| 10.0.0.9 | 21 | ftp | vsftpd |
| 10.0.0.10 | 25 | smtp | Postfix |
| 10.0.0.11 | 53 | dns | bind |
| 10.0.0.12 | 110 | pop3 | Dovecot |
| 10.0.0.13 | 143 | imap | Dovecot |
| 10.0.0.14 | 389 | ldap | OpenLDAP |
| 10.0.0.15 | 636 | ldaps | OpenLDAP |
| 10.0.0.16 | 1433 | mssql | SQL Server |
| 10.0.0.17 | 1521 | oracle | Oracle |
| 10.0.0.18 | 2049 | nfs | Linux |
| 10.0.0.19 | 3306 | mysql | MariaDB |
| 10.0.0.20 | 5432 | postgres | PostgreSQL |
| 10.0.0.21 | 5900 | vnc | TigerVNC |
| 10.0.0.22 | 6379 | redis | Redis |
| 10.0.0.23 | 8000 | http | Django |
| 10.0.0.24 | 8081 | http | Jenkins |
| 10.0.0.25 | 9000 | http | SonarQube |
| 10.0.0.26 | 9200 | http | Elasticsearch |
| 10.0.0.27 | 11211 | memcached | Memcached |
| 10.0.0.28 | 27017 | mongodb | MongoDB |
| 10.0.0.29 | 50000 | http | SAP |
| 10.0.0.30 | 161 | snmp | Net-SNMP |
| 10.0.0.31 | 623 | ipmi | BMC |
| 10.0.0.32 | 873 | rsync | rsync |
| 10.0.0.33 | 1080 | socks | Dante |
| 10.0.0.34 | 1723 | pptp | Windows |
| 10.0.0.35 | 3128 | proxy | Squid |
| 10.0.0.36 | 5060 | sip | Asterisk |
| 10.0.0.37 | 5672 | amqp | RabbitMQ |
| 10.0.0.38 | 6443 | https | Kubernetes |
| 10.0.0.39 | 8888 | http | Jupyter |
| 10.0.0.40 | 10000 | https | Webmin |

The last paragraph of the note.

[^first]: The footnote text, at the end of the document.
