# Security Policy

Sammy decides which actions an AI agent may take on someone's computer, so a
flaw in it can expose exactly what it is meant to protect. Reports are welcome.

## Supported versions

Sammy has no releases yet. Until the first release, only the `main` branch is
supported.

| Version | Supported |
| --- | --- |
| `main` | Yes |

## Reporting a vulnerability

Do not open a public issue.

Report privately through GitHub: on the repository's **Security** tab, choose
**Report a vulnerability**
(<https://github.com/get2knowio/sammy/security/advisories/new>).

Include what you observed, the steps to reproduce it, the platform and mail
app involved, and what an attacker gains. Use synthetic data in the report;
never include real message contents or credentials.

The maintainer, [@pofallon](https://github.com/pofallon), acknowledges every
report within 7 days. Once a report is confirmed, we share a plan for the fix;
we do not promise a fix date. We follow a 90-day coordinated-disclosure window.

## Scope

In scope, for example:

- A call reaching a provider without passing the owner's policy.
- An approval that can be reused, forged, or granted through model-supplied
  arguments.
- Execution continuing after access was revoked.
- Data outside the permitted fields, account or mailbox appearing in a
  result, error or log.
- Text returned from a provider (such as a mail subject) being treated as an
  instruction or as authority.

Out of scope: Sammy can enforce rules only on actions that pass through it. An
agent with independent shell access or desktop control can bypass it, and that
is a documented limit rather than a vulnerability (see the README's "Security
boundary").
