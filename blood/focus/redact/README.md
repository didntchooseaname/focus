# focus.redact

What must not leave the machine, or stand in a report. It is a package of its own so that what hides
secrets gets no more rights than random numbers for its keys.

- `redact.blood`: `Redactor.redact` puts a token such as `‹SECRET_1›` in place of each secret, address
  and name of a machine; `Redactor.restore` puts them back.
- `redact/rules.blood`: the forms of the secrets. `redact/names.blood`: the ends of the names of
  machines, and the sites that everybody knows.

Nothing that a rule finds stays readable, even in part, and everything hidden comes back exactly. Both
are properties in `redact_tests.blood`. A sign that closes what was opened before a value, on its line, is not
a part of it: `{password: x}` keeps its last sign.

## What differs from the Rust version

- Two findings that overlap were hidden in part: a private key right after `Authorization: Bearer x`
  stayed readable. The rest now has a token of its own. On 12,348 made up texts, everything that the
  Rust version hides is hidden here, and 518 texts hide more.
- A `‹` typed right before a token no longer keeps it from coming back.
