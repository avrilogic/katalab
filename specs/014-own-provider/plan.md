# Plan: Sign in with the operator's own identity provider

How it works: [docu/architecture.md](../../docu/architecture.md), *Signing in*.

## Design

**A second adapter, not a wider Google.** Google keeps its client: it finds
people by address and makes accounts, and its ID token is not checked by
signature. The new one (`internal/account/idp`) knows any OpenID provider by its
issuer and hands out nothing but issuer and `sub`. What fits both is shared: the
attempt in a cookie, the code by mail (`askForCode`), the way back
(`ownPath`), problems as codes, the provider of the tests.

**Issuer and `sub` in two columns of `accounts`.** An account has at most one,
as with Google. The issuer is stored, so after a change of the provider an old
`sub` cannot fit a stranger.

**One use of a state.** The attempt lies in a cookie that the answer deletes,
as with Google. In addition the server remembers used states for as long as
they count (`Quota`, in memory like the other limits).

**The provider's description is kept for a minute only.** The button must
notice that the provider is gone; a longer memory would send people to a dead
page. A provider that did not answer is not asked again for ten seconds, or many
waiting visitors would each hold a request for five.

## Dependencies

| What | Version (looked up 2026-12-25) | Why |
|---|---|---|
| `github.com/coreos/go-oidc/v3` | v3.22.0, no v4 | checks signatures against the provider's keys, with their rotation. Own code for JOSE is where mistakes let strangers in; edgegate uses it too |
| `golang.org/x/oauth2` | v0.38.0 | comes with it; exchanges the code |

## Constitution Check

| Principle | How |
|---|---|
| I, simple | No table, no service; two columns, one purpose of a code. Two dependencies, see above |
| II, core | Rules and use cases in `internal/account/idp.go`; the port `Idp` hands out a `Subject` |
| III, contract | `ConfirmIdp`, `DisconnectIdp`, `Account.has_idp`, `GetSiteResponse.idp` in `proto/`; the redirects are plain HTTP |
| IV, nothing trusted | FR-001 to FR-008; calls to the operator's issuer and what it names, over https, no redirects followed, five seconds |
| V, tests | Adapter against a provider on localhost with real keys, store test, every scenario in `tests/api/idp.test.ts`, the pages in `tests/browser/idp.test.ts` |

## Privacy notice

`legal/privacy.md` is part of the image, so it changes with the roll-out and on
Jean's word. Draft for a new part of section 6:

> **Anmelden über id.jeanavril.com (freiwillig).** Das ist mein eigener
> Anmeldedienst auf meinem eigenen Server. Wer dort ein Konto hat, kann es unter
> *Account* mit KataLab verbinden. Ich speichere dann nur dessen Kennung und die
> Adresse des Dienstes, keinen Namen und keine E-Mail-Adresse von dort. Zur
> Bestätigung schicke ich einmalig einen Code an die Adresse Ihres
> KataLab-Kontos. Während der Anmeldung merkt sich das Cookie `katalab_idp` für
> höchstens 15 Minuten den Vorgang; auf den Code wartet das Cookie
> `katalab_idp_code` höchstens eine Stunde. Unter *Account* trennen Sie die
> Verbindung wieder. Rechtsgrundlage ist Art. 6 Abs. 1 lit. b DSGVO.
