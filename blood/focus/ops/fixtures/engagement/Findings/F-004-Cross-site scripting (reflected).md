---
id: F-004
title: Cross-site scripting (reflected)
severity: high
status: draft
assets:
  - admin.example.test
  - 203.0.113.20
attack: []
cwe:
  - CWE-79
  - CWE-80
  - CWE-116
  - CWE-159
burp_type: "2097920"
burp_name: Cross-site scripting (reflected)
burp_host: https://admin.example.test:8443
burp_locations:
  - /login [returnUrl parameter]
---
# Cross-site scripting (reflected)

## Description

Reflected cross-site scripting vulnerabilities arise when data is copied from a request and echoed into the application's immediate response in an unsafe way. An attacker can use the vulnerability to construct a request that, if issued by another application user, will cause JavaScript code supplied by the attacker to execute within the user's browser in the context of that user's session with the application.

The attacker-supplied code can perform a wide variety of actions, such as stealing the victim's session token or login credentials, performing arbitrary actions on the victim's behalf, and logging their keystrokes.

## Evidence

### /login \[returnUrl parameter\]

- URL: `https://admin.example.test:8443/login`
- Confidence: Certain

The value of the **returnUrl** request parameter is copied into the value of an HTML tag attribute.

**Request**

```http
GET /login?returnUrl=%2fdashboard9b1c2%22%3e%3cscript%3ealert(1)%3c%2fscript%3ee4f5a HTTP/1.1
Host: admin.example.test:8443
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
Content-Type: text/html; charset=utf-8
Content-Length: 150
Connection: close

<html><body><form action="/login"><input type="hidden" name="returnUrl" value="/dashboard9b1c2"><script>alert(1)</script>e4f5a"></form></body></html>
```

## Impact

## Remediation

In most situations where user-controllable data is copied into application responses, cross-site scripting attacks can be prevented using two layers of defenses:

- Input should be validated as strictly as possible on arrival, given the kind of content that it is expected to contain.
- User input should be HTML-encoded at any point where it is copied into application responses. All HTML metacharacters, including **\< \> " ' and =**, should be replaced with the corresponding HTML entities (**\&lt;** **\&gt;** etc).

## References

- [Cross-site scripting](https://portswigger.net/web-security/cross-site-scripting)
- [Reflected cross-site scripting](https://portswigger.net/web-security/cross-site-scripting/reflected)
- [Web Vulnerability Scanner](https://portswigger.net/burp/vulnerability-scanner/issue-definitions)

- [CWE-79: Improper Neutralization of Input During Web Page Generation ('Cross-site Scripting')](https://cwe.mitre.org/data/definitions/79.html)
- [CWE-80: Improper Neutralization of Script-Related HTML Tags in a Web Page (Basic XSS)](https://cwe.mitre.org/data/definitions/80.html)
- [CWE-116: Improper Encoding or Escaping of Output](https://cwe.mitre.org/data/definitions/116.html)
- [CWE-159: Failure to Sanitize Special Element](https://cwe.mitre.org/data/definitions/159.html)
- [CAPEC-591: Reflected XSS](https://capec.mitre.org/data/definitions/591.html)
