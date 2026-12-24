---
id: F-005
title: Strict transport security not enforced
severity: low
status: draft
assets:
  - shop.example.test
  - 203.0.113.10
attack: []
cwe:
  - CWE-523
burp_type: "16777984"
burp_name: Strict transport security not enforced
burp_host: https://shop.example.test
burp_locations:
  - /
---
# Strict transport security not enforced

## Description

The application fails to prevent users from connecting to it over unencrypted connections. An attacker able to modify a legitimate user's network traffic could bypass the application's use of SSL/TLS encryption, and use the application as a platform for attacks against its users. This attack is performed by rewriting HTTPS links as HTTP, so that if a targeted user follows a link to the site from an HTTP page, their browser never attempts to use an encrypted connection. The sslstrip tool automates this process.

## Evidence

### /

- URL: `https://shop.example.test/`
- Confidence: Certain

This issue was found in multiple locations under the reported path.

**Request**

```http
GET / HTTP/1.1
Host: shop.example.test
User-Agent: Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.6099.71 Safari/537.36
Connection: close
```

**Response**

```http
HTTP/1.1 200 OK
Date: Tue, 12 Dec 2023 13:28:44 GMT
Content-Type: text/html; charset=utf-8
Set-Cookie: session=7d1f0c3a9b2e4f6a8c0d2e4f6a8b0c1d; Path=/; Secure
Content-Length: 58
Connection: close

<html><body><h1>Example Shop</h1><p>Welcome</p></body></html>
```

## Impact

## Remediation

The application should instruct web browsers to only access the application using HTTPS. To do this, enable HTTP Strict Transport Security (HSTS) by adding a response header with the name 'Strict-Transport-Security' and the value 'max-age=expireTime', where expireTime is the time in seconds that browsers should remember that the site should only be accessed using HTTPS. Consider adding the 'includeSubDomains' flag if appropriate.

## References

- [HTTP Strict Transport Security](https://developer.mozilla.org/en-US/docs/Web/HTTP/Headers/Strict-Transport-Security)
- [sslstrip](https://github.com/moxie0/sslstrip)

- [CWE-523: Unprotected Transport of Credentials](https://cwe.mitre.org/data/definitions/523.html)
