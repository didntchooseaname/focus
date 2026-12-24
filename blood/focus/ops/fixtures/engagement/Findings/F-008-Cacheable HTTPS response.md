---
id: F-008
title: Cacheable HTTPS response
severity: info
status: draft
assets:
  - shop.example.test
  - 203.0.113.10
attack: []
cwe:
  - CWE-524
burp_type: "7340288"
burp_name: Cacheable HTTPS response
burp_host: https://shop.example.test
burp_locations:
  - /static/logo.png
---
# Cacheable HTTPS response

## Description

Unless directed otherwise, browsers may store a local cached copy of content received from web servers.

## Evidence

### /static/logo.png

- URL: `https://shop.example.test/static/logo.png`
- Confidence: Certain

**Request**

```http
GET /static/logo.png HTTP/1.1
Host: shop.example.test
Accept-Encoding: gzip, deflate, br
Accept: text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8
Accept-Language: en-US;q=0.9,en;q=0.8
User-Agent: Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.6099.71 Safari/537.36
Connection: close
Cache-Control: max-age=0
```

**Response**

```http
HTTP/1.1 200 OK
Date: Tue, 12 Dec 2023 13:28:44 GMT
Content-Type: image/png
Cache-Control: public, max-age=86400
Content-Length: 801
Connection: close

[binary content, 801 bytes]
```

## Impact

## Remediation

Applications should return caching directives instructing browsers not to store local copies of any sensitive data.

## References

- [CWE-524: Use of Cache Containing Sensitive Information](https://cwe.mitre.org/data/definitions/524.html)
