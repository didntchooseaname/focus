---
id: F-003
title: SQL injection
severity: high
status: draft
assets:
  - shop.example.test
  - 203.0.113.10
attack: []
cwe:
  - CWE-89
  - CWE-94
  - CWE-116
burp_type: "1049088"
burp_name: SQL injection
burp_host: https://shop.example.test
burp_locations:
  - /product [id parameter]
---
# SQL injection

## Description

SQL injection vulnerabilities arise when user-controllable data is incorporated into database SQL queries in an unsafe manner. An attacker can supply crafted input to break out of the data context in which their input appears and interfere with the structure of the surrounding query.

A wide range of damaging attacks can often be delivered via SQL injection, including reading or modifying critical application data, interfering with application logic, escalating privileges within the database and taking control of the database server.

## Evidence

### /product \[id parameter\]

- URL: `https://shop.example.test/product`
- Confidence: Firm

The **id** parameter appears to be vulnerable to SQL injection attacks. A single quote was submitted in the id parameter, and a database error message was returned. Two single quotes were then submitted and the error message disappeared. You should review the contents of the error message, and the application's handling of other input, to confirm whether a vulnerability is present.

The database appears to be **MySQL**.

**Request**

```http
GET /product?id=1042%27 HTTP/1.1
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
HTTP/1.1 500 Internal Server Error
Date: Tue, 12 Dec 2023 13:28:44 GMT
Content-Type: text/html; charset=utf-8
Content-Length: 214
Connection: close

<html><body><h1>Database error</h1><pre>You have an error in your SQL syntax; check the manual that corresponds to your MySQL server version for the right syntax to use near ''1042''' at line 1</pre></body></html>
```

**Request**

```http
GET /product?id=1042%27%27 HTTP/1.1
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
Content-Length: 12523
Connection: close

<html><body><table>
<tr><td>SKU-00000</td><td>Trail running shoe, size 36</td><td>49.90</td></tr>
<tr><td>SKU-00001</td><td>Trail running shoe, size 37</td><td>50.90</td></tr>
<tr><td>SKU-00002</td><td>Trail running shoe, size 38</td><td>51.90</td></tr>
<tr><td>SKU-00003</td><td>Trail running shoe, size 39</td><td>52.90</td></tr>
<tr><td>SKU-00004</td><td>Trail running shoe, size 40</td><td>53.90</td></tr>
<tr><td>SKU-00005</td><td>Trail running shoe, size 41</td><td>54.90</td></tr>
<tr><td>SKU-00006</td><td>Trail running shoe, size 42</td><td>55.90</td></tr>
<tr><td>SKU-00007</td><td>Trail running shoe, size 43</td><td>56.90</td></tr>
<tr><td>SKU-00008</td><td>Trail running shoe, size 44</td><td>57.90</td></tr>
<tr><td>SKU-00009</td><td>Trail running shoe, size 45</td><td>58.90</td></tr>
<tr><td>SKU-00010</td><td>Trail running shoe, size 46</td><td>59.90</td></tr>
<tr><td>SKU-00011</td><td>Trail running shoe, size 47</td><td>60.90</td></tr>
<tr><td>SKU-00012</td><td>Trail running shoe, size 36</td><td>61.90</td></tr>
<tr><td>SKU-00013</td><td>Trail running shoe, size 37</td><td>62.90</td></tr>
<tr><td>SKU-00014</td><td>Trail running shoe, size 38</td><td>63.90</td></tr>
<tr><td>SKU-00015</td><td>Trail running shoe, size 39</td><td>64.90</td></tr>
<tr><td>SKU-00016</td><td>Trail running shoe, size 40</td><td>65.90</td></tr>
<tr><td>SKU-00017</td><td>Trail running shoe, size 41</td><td>66.90</td></tr>
<tr><td>SKU-00018</td><td>Trail running shoe, size 42</td><td>67.90</td></tr>
<tr><td>SKU-00019</td><td>Trail running shoe, size 43</td><td>68.90</td></tr>
<tr><td>SKU-00020</td><td>Trail running shoe, size 44</td><td>69.90</td></tr>
<tr><td>SKU-00021</td><td>Trail running shoe, size 45</td><td>70.90</td></tr>
<tr><td>SKU-00022</td><td>Trail running shoe, size 46</td><td>71.90</td></tr>
<tr><td>SKU-00023</td><td>Trail running shoe, size 47</td><td>72.90</td></tr>
<tr><td>SKU-00024</td><td>Trail running shoe, size 36</td><td>73.90</td></tr>
<tr><td>SKU-00025</td><td>Trail running shoe, size 37</td><td>74.90</td></tr>
<tr><td>SKU-00026</td><td>Trail running shoe, size 38</td><td>75.90</td></tr>
<tr><td>SKU-00027</td><td>Trail running shoe, size 39</td><td>76.90</td></tr>
<tr><td>SKU-00028</td><td>Trail running shoe, size 40</td><td>77.90</td></tr>
<tr><td>SKU-00029</td><td>Trail running shoe, size 41</td><td>78.90</td></tr>
<tr><td>SKU-00030</td><td>Trail running shoe, size 42</td><td>49.90</td></tr>
<tr><td>SKU-00031</td><td>Trail running shoe, size 43</td><td>50.90</td></tr>
<tr><td>SKU-00032</td><td>Trail running shoe, size 44</td><td>51.90</td></tr>
<tr><td>SKU-00033</td><td>Trail running shoe, size 45</td><td>52.90</td></tr>
<tr><td>SKU-00034</td><td>Trail running shoe, size 46</td><td>53.90</td></tr>
<tr><td>SKU-00035</td><td>Trail running shoe, size 47</td><td>54.90</td></tr>
<tr><td>SKU-00036</td><td>Trail running shoe, size 36</td><td>55.90</td></tr>
<tr><td>SKU-00037</td><td>Trail running shoe, size 37</td><td>56.90</td></tr>
<tr><td>SKU-00038</td><td>Trail running shoe, size 38</td><td>57.90</td></tr>
<tr><td>SKU-00039</td><td>Trail running shoe, size 39</td><td>58.90</td></tr>
<tr><td>SKU-00040</td><td>Trail running shoe, size 40</td><td>59.90</td></tr>
<tr><td>SKU-00041</td><td>Trail running shoe, size 41</td><td>60.90</td></tr>
<tr><td>SKU-00042</td><td>Trail running shoe, size 42</td><td>61.90</td></tr>
<tr><td>SKU-00043</td><td>Trail running shoe, size 43</td><td>62.90</td></tr>
<tr><td>SKU-00044</td><td>Trail running shoe, size 44</td><td>63.90</td></tr>
<tr><td>SKU-00045</td><td>Trail running shoe, size 45</td><td>64.90</td></tr>
<tr><td>SKU-00046</td><td>Trail running shoe, size 46</td><td>65.90</td></tr>
<tr><td>SKU-00047</td><td>Trail running shoe, size 47</td><td>66.90</td></tr>
<tr><td>SKU-00048</td><td>Trail running shoe, size 36</td><td>67.90</td></tr>
<tr><td>SKU-00049</td><td>Trail running shoe, size 37</td><td>68.90</td></tr>
[8603 more bytes not shown]
```

## Impact

## Remediation

The most effective way to prevent SQL injection attacks is to use parameterized queries (also known as prepared statements) for all database access. This method uses two steps to incorporate potentially tainted data into SQL queries: first, the application specifies the structure of the query, leaving placeholders for each item of user input; second, the application specifies the contents of each placeholder.

The application should handle errors in a generic manner and use `PreparedStatement` for the product query.

## References

- [SQL injection](https://portswigger.net/web-security/sql-injection)

- [CWE-89: Improper Neutralization of Special Elements used in an SQL Command ('SQL Injection')](https://cwe.mitre.org/data/definitions/89.html)
- [CWE-94: Improper Control of Generation of Code ('Code Injection')](https://cwe.mitre.org/data/definitions/94.html)
- [CWE-116: Improper Encoding or Escaping of Output](https://cwe.mitre.org/data/definitions/116.html)
- [CAPEC-66: SQL Injection](https://capec.mitre.org/data/definitions/66.html)
