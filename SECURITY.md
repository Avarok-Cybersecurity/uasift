# Security Policy

## Supported versions

| Version | Supported |
|---|---|
| default branch (`main`) | yes |
| latest 0.x minor | yes |
| anything else | no |

Security fixes ship in a patch release of the latest minor version.

## Reporting a vulnerability

Please report privately, not in a public issue: open a private security advisory at
<https://github.com/Avarok-Cybersecurity/uasift/security/advisories/new>.

Include the uasift version or commit, the Node.js version, and the user-agent string or header
set that shows the problem. Expect an acknowledgement within a few days. Fixes are developed
privately and disclosed with the patched release, crediting the reporter unless you prefer
otherwise.

## Threat model

uasift parses untrusted user-agent strings and HTTP request headers. Parsing performs no
I/O, and the crate forbids `unsafe` code. Input is cut to 500 UTF-16 code units before it is parsed.

**In scope:**

- memory unsafety of any kind, including in a dependency we rely on;
- a crash, abort or exception other than those ua-parser-js 2.0.11 raises for the same input
  (docs/spec/01-api.md), and any hang;
- super-linear time or unbounded memory for a given input length (regular-expression denial of
  service included);
- a result that contains text not present in the input or in the documented name tables.

**Out of scope:**

- Behaviour that matches ua-parser-js 2.0.11 and is documented in `docs/COMPAT.md`.
- User-supplied regex-map extensions: they run as JavaScript regular expressions in your process,
  with whatever cost their patterns have.
