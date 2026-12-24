---
id: F-006
title: Email addresses disclosed
severity: info
status: draft
assets:
  - shop.example.test
  - 203.0.113.10
attack: []
cwe:
  - CWE-200
burp_type: "6291968"
burp_name: Email addresses disclosed
burp_host: https://shop.example.test
burp_locations:
  - /contact
---
# Email addresses disclosed

## Description

The presence of email addresses within application responses does not necessarily constitute a security vulnerability. Email addresses may appear intentionally within contact information, and many applications (such as web mail) include arbitrary third-party email addresses within their core content.

## Evidence

### /contact

- URL: `https://shop.example.test/contact`
- Confidence: Certain

The following email addresses were disclosed in the response:

- support@example.test
- sales@example.test

**Request**

```http
GET /contact HTTP/1.1
Host: shop.example.test
Accept-Encoding: gzip, deflate, br
Accept: text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8
Accept-Language: en-US;q=0.9,en;q=0.8
User-Agent: Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.6099.71 Safari/537.36
Connection: close
Cache-Control: max-age=0
Cookie: session=7d1f0c3a9b2e4f6a8c0d2e4f6a8b0c1d
```

**Response**

```http
HTTP/1.1 200 OK
Date: Tue, 12 Dec 2023 13:28:44 GMT
Content-Type: text/html; charset=utf-8
Content-Length: 86
Connection: close

<html><body><p>Write to support@example.test or sales@example.test.</p></body></html>
```

## Impact

## Remediation

Consider removing any email addresses that are unnecessary, or replacing personal addresses with anonymous mailbox addresses (such as helpdesk@example.com).

## References

- [CWE-200: Exposure of Sensitive Information to an Unauthorized Actor](https://cwe.mitre.org/data/definitions/200.html)
