# focus.http

The requests of Focus to a server: the providers of the assistant, the services that host a vault, the
releases. The program `curl` carries them. Git reaches its servers by itself.

```blood
let request = Request {
    url: "https://example.org/v1/models"
    schemes: [.Https, .LocalHttp]
    redirects: .Refused([Header.new("Authorization", "Bearer $key")])
    silence: std.time.seconds(30)
    limit: 4 << 20
}
provide { Http.Curl(curl_environment()) } {     // once, at the root of the program
    let answer = request.send(stop)?
    defer Answer.close(move answer)
    while answer.next(stop)? is .Some(piece) { .. }
}
```

- `request.blood`: `Request`, `Header`, `Scheme`, `Redirects`, and `is_loopback`.
- `http.blood`: the service `Http` and `Answer`, with `next`, `read_all`, `read_start` and `field`.
- `curl.blood`: the layer `Http.Curl`, what `curl` is told and what it says.
- `replies.blood`: the layer `Http.Written`, for the tests of what sends requests.
- `lines.blood`: `Lines`, for an answer that is read line by line. `failure.blood`: `Failure`.

## What it promises

- What a request holds, its keys included, reaches `curl` on its standard input. Its command line is
  always `-q -K -`. It gets a short list of variables, without the keys of the user and without the
  libraries that an AppImage brings.
- No text can become another setting or another header.
- An address goes nowhere if its scheme is not one of the request. `LocalHttp` is for this machine alone.
- A request with keys follows no redirection: `Redirects` cannot say both. One that is followed stays on
  its scheme, so a request over TLS stays over TLS.
- Every wait has an end: 10 seconds to connect, `silence` between two pieces, `whole` for the exchange if
  it is given. A stop is seen within 20 milliseconds, and the program is ended with its answer.
- A body has the limit of its request, a head 256 KiB, and a line of `Lines` the limit of each call.
- What is said to this machine does not go through a proxy.

## Tests

`Http.Written` gives answers written in advance, cut where the test wants, and `Log.sent` what was
asked. It checks the requests and counts the bodies as `Http.Curl` does.

```blood
provide { std.sys.Process.Test, Http.Written([Reply { status: 429, fields: [("Retry-After", "3")] }]) } { .. }
```

## Choices

- `http` and `tls` of Blood are not used: nobody audited their TLS, and a package that holds keys would get
  the right to open sockets. The service has the shape of theirs, so another layer can take the place of
  `curl` one day.
- HTTP/1.1 is asked for: each request has a program of its own, so nothing would share a connection.
- `Answer` is linear, so no path of a function leaves a program behind.
- A header keeps its value from `Show`, but its memory is not wiped. The text given to `curl` is.
