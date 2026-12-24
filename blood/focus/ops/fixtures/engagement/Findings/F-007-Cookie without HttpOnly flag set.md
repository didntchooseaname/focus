---
id: F-007
title: Cookie without HttpOnly flag set
severity: low
status: draft
assets:
  - shop.example.test
  - 203.0.113.10
attack: []
cwe:
  - CWE-16
burp_type: "5244416"
burp_name: Cookie without HttpOnly flag set
burp_host: https://shop.example.test
burp_locations:
  - /login
---
# Cookie without HttpOnly flag set

## Description

If the HttpOnly attribute is set on a cookie, then the cookie's value cannot be read or set by client-side JavaScript. This measure makes certain client-side attacks, such as cross-site scripting, slightly harder to exploit by preventing them from trivially capturing the cookie's value via an injected script.

## Evidence

### /login

- URL: `https://shop.example.test/login`
- Confidence: Firm

The following cookie was issued by the application and does not have the HttpOnly flag set:

- **session**

The cookie appears to contain a session token, which may increase the risk associated with this issue. You should review the contents of the cookie to determine its function.

**Request**

```http
POST /login HTTP/1.1
Host: shop.example.test
Content-Type: application/x-www-form-urlencoded
User-Agent: Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.6099.71 Safari/537.36
Content-Length: 37
Connection: close

username=ada&password=Spring2023%21
```

**Response**

```http
HTTP/1.1 302 Found
Date: Tue, 12 Dec 2023 13:28:44 GMT
Location: /account
Set-Cookie: session=0f9e8d7c6b5a49382716051f2e3d4c5b; Path=/; Secure
Content-Length: 0
Connection: close
```

## Impact

## Remediation

There is usually no good reason not to set the HttpOnly flag on all cookies. Unless you specifically require legitimate client-side scripts within your application to read or set a cookie's value, you should set the HttpOnly flag by including this attribute within the relevant Set-cookie directive.

## References

- [CWE-16: Configuration](https://cwe.mitre.org/data/definitions/16.html)
