# Feature Specification: Sign in with the operator's own identity provider

**Feature Branch**: `claude/idp-login-129055`

**Created**: 2026-12-25

**Status**: Built, not rolled out

**Input**: Jean, 2026-12-24: his own identity provider idp (`https://id.jeanavril.com`, OpenID Connect) as one more way into his services, KataLab among them. Password and Google stay as they are.

## Why

Jean has one sign-in with a passkey for his services now. KataLab should take
it too, without depending on it: idp may be down, and who controls idp must not
get into an account whose owner never connected it.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Connect the own account (Priority: P1)

Who is signed in connects their account at the provider under *Account*, with
the proof of [spec 013](../013-google-address/spec.md): a code by mail.

**Acceptance Scenarios**:

1. **Given** a signed-in member, **When** they choose *Connect* and sign in at the provider, **Then** nothing is connected yet. A code goes to the address of their KataLab account, and with it both are connected.
2. **Given** the right code, **When** it is entered in another browser, or in this one by another account, **Then** it is refused.
3. **Given** an account at the provider that is connected with another KataLab account, **When** somebody wants to connect it, **Then** they are refused with the reason, and no mail goes out.
4. **Given** nobody is signed in, or somebody else since the beginning, **When** the browser comes back from the provider, **Then** nothing is connected.

### User Story 2 - Sign in with it (Priority: P1)

**Acceptance Scenarios**:

1. **Given** a connected account, **When** its owner uses the button on the sign-in page, **Then** they are signed in and on the page they wanted.
2. **Given** an account at the provider that nobody has connected, **When** it signs in, **Then** there is no session and no new account, also if a KataLab account has the same address. The sign-in page says how to connect.
3. **Given** the provider does not answer, **When** somebody uses the button, **Then** they are back on the sign-in page, which says so. Password and Google work as ever.
4. **Given** an installation without the settings, **When** somebody opens the sign-in page or *Account*, **Then** there is no trace of a provider.

### User Story 3 - Disconnect it (Priority: P2)

**Acceptance Scenarios**:

1. **Given** a connected account, **When** its owner disconnects it under *Account*, **Then** the provider opens it no more, and every other browser is signed out.
2. **Given** an account with neither a password nor Google, **When** its owner disconnects the provider, **Then** they are refused and told to get a password first.

### Edge Cases

- No mail can be sent: nothing can be connected, as in spec 013. The code counts towards the same limits.
- The provider sends the browser back without a sign-in, for example because this person may not use KataLab: the page says so.
- The operator enters another issuer: the old connections open nothing any more. Who had one disconnects it and connects again.

## Requirements *(mandatory)*

- **FR-001**: Authorisation code flow with PKCE (S256), state and nonce. A state counts once, for 15 minutes, in the browser that began.
- **FR-002**: The ID token counts only with a signature by a key the provider publishes, the right issuer, audience and nonce, and before it expires. If the provider announces that its answers name it (`iss`, RFC 9207), one without or with another name is refused.
- **FR-003**: A person is known by issuer and `sub`, nothing else. The server asks for nothing else either: the scope is `openid`, so no name and no address arrives.
- **FR-004**: An unknown `sub` MUST NOT make an account and MUST NOT be connected by itself.
- **FR-005**: To connect, the person signs in at the provider anew (`prompt=login`), so that nobody connects whoever used the browser last.
- **FR-006**: Issuer, client id, client secret and label come from the environment. The secret appears in no log, answer or error text.
- **FR-007**: After signing in, the browser goes to a page of this site only.
- **FR-008**: `ConfirmIdp` and `DisconnectIdp` are for members only.

## Success Criteria *(mandatory)*

- **SC-001**: Whoever controls the provider, or an address, gets only into accounts whose owners have connected it.
- **SC-002**: With the provider switched off, signing in with password or Google does not change in any way.

## Later

- Hearing of a sign-out at the provider (back-channel logout). Until then a session lasts its 30 days, or until the connection is taken away or the password changed.
- Connecting Google under *Account* the same way (spec 013, *Later*).
