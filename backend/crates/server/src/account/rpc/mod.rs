//! Serves AccountService, checks the session cookie of every other call, and leads browsers
//! to other providers and back.

mod google;
mod idp;
mod session;
mod way;

use std::sync::Arc;

use axum::http::{HeaderValue, header};
use connectrpc::{ConnectError, RequestContext, Response, ServiceRequest, ServiceResult};
use katalab_api::v1 as pb;
use katalab_core::account::{Account, Caller, Service, Typing};
use katalab_core::kernel::Result as Checked;

use self::google::{PROOF_COOKIE, own_path};
use self::idp::IDP_PROOF_COOKIE;
use self::session::cookie_of;
pub use self::session::{Authorize, COOKIE_NAME, GUEST_COOKIE};
use self::way::{to_connection, to_line_from, to_opening};
use crate::rpcx::{self, actor, id, time, to_connect};

/// Implements [`pb::AccountService`]. That has a call `Register`, so the router takes it with
/// `pb::AccountServiceExt::register(handler, router)`.
pub struct Handler {
    pub service: Arc<Service>,
    /// Keeps the cookies off plain HTTP; off only in development.
    pub cookie_secure: bool,
    /// Takes the client's address from X-Forwarded-For; only behind a proxy that sets it.
    pub trust_proxy: bool,
}

/// Who makes the call; for those that need a session.
fn me(ctx: &RequestContext) -> Result<Caller, ConnectError> {
    ctx.extensions().get().cloned().ok_or_else(|| {
        tracing::error!(path = ctx.path(), "call without a session");
        ConnectError::internal("internal error")
    })
}

/// An answer with these cookies.
fn answer<M, const N: usize>(message: M, cookies: [HeaderValue; N]) -> ServiceResult<M> {
    let mut res = Response::new(message);
    for cookie in cookies {
        res.headers.append(header::SET_COOKIE, cookie);
    }
    Ok(res)
}

impl Handler {
    /// Has something done that must not stop halfway when the tab closes.
    async fn whole<T, F>(
        &self,
        work: impl FnOnce(Arc<Service>) -> F + Send,
    ) -> Result<T, ConnectError>
    where
        T: Send + 'static,
        F: Future<Output = Checked<T>> + Send + 'static,
    {
        let done = rpcx::whole(work(self.service.clone()));
        done.await.map_err(to_connect)
    }

    fn client(&self, ctx: &RequestContext) -> String {
        rpcx::client(ctx, self.trust_proxy)
    }

    /// Takes one of the two cookies away that prove an address with a code.
    fn no_proof(&self, cookie: &str) -> HeaderValue {
        self.cookie(cookie, "", katalab_core::kernel::Duration::ZERO)
    }

    fn to_proto(&self, a: Account) -> pb::Account {
        pb::Account {
            id: a.id.to_string(),
            has_password: !a.password_hash.is_empty(),
            has_google: !a.google_sub.is_empty(),
            has_idp: !a.idp.is_nobody(),
            kept_by: self.service.label_of(&a.kept_by),
            email: a.email,
            name: a.name,
            is_admin: a.admin,
            created_at: time(a.created_at).into(),
            ends_at: a.ends_at.map(time).into(),
            held_at: a.held_at.map(time).into(),
            ..Default::default()
        }
    }
}

impl pb::AccountService for Handler {
    async fn sign_in(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::SignInRequest>,
    ) -> ServiceResult<pb::SignInResponse> {
        let agent = ctx.header(header::USER_AGENT);
        let typing = Typing {
            email: r.email.to_owned(),
            password: r.password.to_owned(),
            client: self.client(&ctx),
            address: rpcx::address(&ctx, self.trust_proxy),
            agent: agent
                .and_then(|v| v.to_str().ok())
                .unwrap_or_default()
                .to_owned(),
        };
        let next = own_path(r.next).to_owned();
        let end = self
            .whole(|s| async move { s.sign_in(&typing, &next).await })
            .await?;
        let here = end.arrival;
        if here.session.is_empty() {
            let waits = self.way_cookie(&(end.away + &here.newcomer));
            let message = pb::SignInResponse {
                address: end.address,
                newcomer: !here.newcomer.is_empty(),
                ..Default::default()
            };
            return answer(message, [waits]);
        }
        let message = pb::SignInResponse {
            account: here.account.map(|a| self.to_proto(a)).into(),
            ..Default::default()
        };
        answer(message, [self.session_cookie(&here.session)])
    }

    async fn sign_out(
        &self,
        ctx: RequestContext,
        _: ServiceRequest<'_, pb::SignOutRequest>,
    ) -> ServiceResult<pb::SignOutResponse> {
        let token = cookie_of(ctx.headers(), COOKIE_NAME).to_owned();
        self.whole(|s| async move { s.sign_out(&token).await })
            .await?;
        answer(Default::default(), [self.session_cookie("")])
    }

    async fn get_me(
        &self,
        ctx: RequestContext,
        _: ServiceRequest<'_, pb::GetMeRequest>,
    ) -> ServiceResult<pb::GetMeResponse> {
        let c = me(&ctx)?;
        Response::ok(pb::GetMeResponse {
            account: self.to_proto(c.account).into(),
            silent: c.silent,
            ..Default::default()
        })
    }

    async fn change_password(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::ChangePasswordRequest>,
    ) -> ServiceResult<pb::ChangePasswordResponse> {
        let (c, client) = (me(&ctx)?, self.client(&ctx));
        let (r, from) = (r.to_owned_message(), rpcx::address(&ctx, self.trust_proxy));
        let (current, new) = (r.current_password, r.new_password);
        let done = self
            .whole(|s| async move { s.change_password(&c, &current, &new, &client, &from).await });
        Response::ok(pb::ChangePasswordResponse {
            address: done.await?,
            ..Default::default()
        })
    }

    async fn list_accounts(
        &self,
        ctx: RequestContext,
        _: ServiceRequest<'_, pb::ListAccountsRequest>,
    ) -> ServiceResult<pb::ListAccountsResponse> {
        let list = self.service.list(&actor(&ctx)?).await.map_err(to_connect)?;
        Response::ok(pb::ListAccountsResponse {
            accounts: list.into_iter().map(|a| self.to_proto(a)).collect(),
            ..Default::default()
        })
    }

    async fn create_account(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::CreateAccountRequest>,
    ) -> ServiceResult<pb::CreateAccountResponse> {
        let actor = actor(&ctx)?;
        let done = self.service.create_by(&actor, r.email, r.name, r.is_admin);
        let (a, password) = done.await.map_err(to_connect)?;
        Response::ok(pb::CreateAccountResponse {
            account: self.to_proto(a).into(),
            password,
            ..Default::default()
        })
    }

    async fn delete_gone_accounts(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::DeleteGoneAccountsRequest>,
    ) -> ServiceResult<pb::DeleteGoneAccountsResponse> {
        let actor = actor(&ctx)?;
        let ids = r.ids.iter().map(|text| id(text));
        let ids = ids.collect::<Result<Vec<_>, _>>()?;
        self.whole(|s| async move { s.let_go(&actor, &ids).await })
            .await?;
        Response::ok(Default::default())
    }

    async fn register(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::RegisterRequest>,
    ) -> ServiceResult<pb::RegisterResponse> {
        let (r, client) = (r.to_owned_message(), self.client(&ctx));
        self.whole(|s| async move { s.register(&r.name, &r.email, &r.password, &client).await })
            .await?;
        Response::ok(Default::default())
    }

    async fn confirm_registration(
        &self,
        _: RequestContext,
        r: ServiceRequest<'_, pb::ConfirmRegistrationRequest>,
    ) -> ServiceResult<pb::ConfirmRegistrationResponse> {
        let r = r.to_owned_message();
        let done = self.whole(|s| async move { s.confirm(&r.token).await });
        let (a, token) = done.await?;
        let message = pb::ConfirmRegistrationResponse {
            account: self.to_proto(a).into(),
            ..Default::default()
        };
        answer(message, [self.session_cookie(&token)])
    }

    async fn request_password(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::RequestPasswordRequest>,
    ) -> ServiceResult<pb::RequestPasswordResponse> {
        let (r, client) = (r.to_owned_message(), self.client(&ctx));
        self.whole(|s| async move { s.forgot_password(&r.email, &client).await })
            .await?;
        Response::ok(Default::default())
    }

    async fn reset_password(
        &self,
        _: RequestContext,
        r: ServiceRequest<'_, pb::ResetPasswordRequest>,
    ) -> ServiceResult<pb::ResetPasswordResponse> {
        let r = r.to_owned_message();
        let done = self.whole(|s| async move { s.reset_password(&r.token, &r.new_password).await });
        let (a, token) = done.await?;
        let message = pb::ResetPasswordResponse {
            account: self.to_proto(a).into(),
            ..Default::default()
        };
        answer(message, [self.session_cookie(&token)])
    }

    async fn confirm_google(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::ConfirmGoogleRequest>,
    ) -> ServiceResult<pb::ConfirmGoogleResponse> {
        let proof = cookie_of(ctx.headers(), PROOF_COOKIE).to_owned();
        let r = r.to_owned_message();
        let done = self.whole(|s| async move { s.confirm_google(&proof, &r.code).await });
        let (a, token) = done.await?;
        let message = pb::ConfirmGoogleResponse {
            account: self.to_proto(a).into(),
            ..Default::default()
        };
        let session = self.session_cookie(&token);
        answer(message, [self.no_proof(PROOF_COOKIE), session])
    }

    async fn disconnect_google(
        &self,
        _: RequestContext,
        r: ServiceRequest<'_, pb::DisconnectGoogleRequest>,
    ) -> ServiceResult<pb::DisconnectGoogleResponse> {
        let r = r.to_owned_message();
        self.whole(|s| async move { s.disconnect_google(&r.token).await })
            .await?;
        Response::ok(Default::default())
    }

    async fn delete_account(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::DeleteAccountRequest>,
    ) -> ServiceResult<pb::DeleteAccountResponse> {
        let (c, client, r) = (me(&ctx)?, self.client(&ctx), r.to_owned_message());
        self.whole(|s| async move { s.delete(&c, &r.email, &r.password, &client).await })
            .await?;
        answer(Default::default(), [self.session_cookie("")])
    }

    async fn confirm_idp(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::ConfirmIdpRequest>,
    ) -> ServiceResult<pb::ConfirmIdpResponse> {
        let proof = cookie_of(ctx.headers(), IDP_PROOF_COOKIE).to_owned();
        let (a, r) = (me(&ctx)?.account, r.to_owned_message());
        let done = self.whole(|s| async move { s.confirm_idp(&a, &proof, &r.code).await });
        let message = pb::ConfirmIdpResponse {
            account: self.to_proto(done.await?).into(),
            ..Default::default()
        };
        answer(message, [self.no_proof(IDP_PROOF_COOKIE)])
    }

    async fn disconnect_idp(
        &self,
        ctx: RequestContext,
        _: ServiceRequest<'_, pb::DisconnectIdpRequest>,
    ) -> ServiceResult<pb::DisconnectIdpResponse> {
        let c = me(&ctx)?;
        let done = self.whole(|s| async move { s.disconnect_idp(&c).await });
        Response::ok(pb::DisconnectIdpResponse {
            account: self.to_proto(done.await?).into(),
            ..Default::default()
        })
    }

    async fn begin_link(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::BeginLinkRequest>,
    ) -> ServiceResult<pb::BeginLinkResponse> {
        let (c, client) = (me(&ctx)?, self.client(&ctx));
        let begun = self.service.begin_link(&c, r.password, &client).await;
        let (address, token) = begun.map_err(to_connect)?;
        let message = pb::BeginLinkResponse {
            address,
            ..Default::default()
        };
        answer(message, [self.way_cookie(&token)])
    }

    async fn get_newcomer(
        &self,
        ctx: RequestContext,
        _: ServiceRequest<'_, pb::GetNewcomerRequest>,
    ) -> ServiceResult<pb::GetNewcomerResponse> {
        let found = self.service.newcomer(self.way_of(ctx.headers())).await;
        let (who, opening) = found.map_err(to_connect)?;
        Response::ok(pb::GetNewcomerResponse {
            email: who.email,
            name: who.name,
            opening: to_opening(opening).into(),
            ..Default::default()
        })
    }

    async fn join_as_newcomer(
        &self,
        ctx: RequestContext,
        _: ServiceRequest<'_, pb::JoinAsNewcomerRequest>,
    ) -> ServiceResult<pb::JoinAsNewcomerResponse> {
        let way = self.way_of(ctx.headers()).to_owned();
        let done = self.whole(|s| async move { s.join_as_newcomer(&way).await });
        let (a, session, next) = done.await?;
        let message = pb::JoinAsNewcomerResponse {
            account: self.to_proto(a).into(),
            next,
            ..Default::default()
        };
        let session = self.session_cookie(&session);
        answer(message, [self.way_cookie(""), session])
    }

    async fn link_newcomer(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::LinkNewcomerRequest>,
    ) -> ServiceResult<pb::LinkNewcomerResponse> {
        let way = self.way_of(ctx.headers()).to_owned();
        let (r, client) = (r.to_owned_message(), self.client(&ctx));
        let done = self
            .whole(|s| async move { s.link_newcomer(&way, &r.email, &r.password, &client).await });
        let (a, session, next) = done.await?;
        let message = pb::LinkNewcomerResponse {
            account: self.to_proto(a).into(),
            next,
            ..Default::default()
        };
        let session = self.session_cookie(&session);
        answer(message, [self.way_cookie(""), session])
    }

    async fn begin_move(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::BeginMoveRequest>,
    ) -> ServiceResult<pb::BeginMoveResponse> {
        let (c, client) = (me(&ctx)?, self.client(&ctx));
        let begun = self.service.begin_move(&c, r.password, &client).await;
        let (address, token) = begun.map_err(to_connect)?;
        let message = pb::BeginMoveResponse {
            address,
            ..Default::default()
        };
        answer(message, [self.way_cookie(&token)])
    }

    async fn begin_take_back(
        &self,
        ctx: RequestContext,
        _: ServiceRequest<'_, pb::BeginTakeBackRequest>,
    ) -> ServiceResult<pb::BeginTakeBackResponse> {
        let (c, client) = (me(&ctx)?, self.client(&ctx));
        let begun = self.service.begin_take_back(&c, &client).await;
        let (address, token) = begun.map_err(to_connect)?;
        let message = pb::BeginTakeBackResponse {
            address,
            ..Default::default()
        };
        answer(message, [self.way_cookie(&token)])
    }

    async fn get_take_back(
        &self,
        ctx: RequestContext,
        _: ServiceRequest<'_, pb::GetTakeBackRequest>,
    ) -> ServiceResult<pb::GetTakeBackResponse> {
        let (c, way) = (me(&ctx)?, self.way_of(ctx.headers()));
        let email = self.service.taking_back(&c, way).await;
        Response::ok(pb::GetTakeBackResponse {
            email: email.map_err(to_connect)?,
            ..Default::default()
        })
    }

    async fn take_back(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::TakeBackRequest>,
    ) -> ServiceResult<pb::TakeBackResponse> {
        let way = self.way_of(ctx.headers()).to_owned();
        let (c, r) = (me(&ctx)?, r.to_owned_message());
        self.whole(|s| async move { s.take_back(&c, &way, &r.new_password).await })
            .await?;
        answer(Default::default(), [self.way_cookie("")])
    }

    async fn get_connection(
        &self,
        ctx: RequestContext,
        _: ServiceRequest<'_, pb::GetConnectionRequest>,
    ) -> ServiceResult<pb::GetConnectionResponse> {
        let found = self.service.connection(&actor(&ctx)?);
        let (from, c) = found.map_err(to_connect)?;
        Response::ok(pb::GetConnectionResponse {
            connection: to_connection(c).into(),
            line_from: to_line_from(from).into(),
            ..Default::default()
        })
    }

    async fn connect_with_line(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::ConnectWithLineRequest>,
    ) -> ServiceResult<pb::ConnectWithLineResponse> {
        let (c, r, client) = (me(&ctx)?, r.to_owned_message(), self.client(&ctx));
        let done =
            self.whole(|s| async move { s.connect(&c, &r.password, &r.line, &client).await });
        Response::ok(pb::ConnectWithLineResponse {
            connection: to_connection(done.await?).into(),
            ..Default::default()
        })
    }

    async fn try_line_again(
        &self,
        ctx: RequestContext,
        _: ServiceRequest<'_, pb::TryLineAgainRequest>,
    ) -> ServiceResult<pb::TryLineAgainResponse> {
        let actor = actor(&ctx)?;
        let done = self.whole(|s| async move { s.try_line_again(&actor).await });
        Response::ok(pb::TryLineAgainResponse {
            connection: to_connection(done.await?).into(),
            ..Default::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use katalab_core::kernel::Time;
    use sqlx::postgres::PgPoolOptions;

    use super::*;

    /// A service for tests that never ask the database: there is none.
    pub(super) async fn service() -> Service {
        let db = PgPoolOptions::new().connect_lazy("postgres://nobody@127.0.0.1:1/none");
        Service::new(
            Arc::new(crate::account::pg::Store(db.unwrap())),
            Arc::new(crate::password::Argon::default()),
            Arc::new(Time::now_utc),
            Arc::new(uuid::Uuid::now_v7),
        )
        .await
    }

    pub(super) fn handler(service: Service) -> Arc<Handler> {
        Arc::new(Handler {
            service: Arc::new(service),
            cookie_secure: true,
            trust_proxy: false,
        })
    }

    #[tokio::test]
    async fn cookies_as_browsers_know_them() {
        let mut h = Handler {
            service: Arc::new(service().await),
            cookie_secure: true,
            trust_proxy: false,
        };
        for (got, want) in [
            (
                h.session_cookie("t"),
                "katalab_session=t; Path=/; Max-Age=2592000; HttpOnly; Secure; SameSite=Lax",
            ),
            (
                h.way_cookie("t"),
                "__Host-katalab_way=t; Path=/; Max-Age=900; HttpOnly; Secure; SameSite=Lax",
            ),
            (
                h.way_cookie(""),
                "__Host-katalab_way=; Path=/; Max-Age=0; HttpOnly; Secure; SameSite=Lax",
            ),
        ] {
            assert_eq!(got, want);
        }
        h.cookie_secure = false;
        let want = "katalab_way=t; Path=/; Max-Age=900; HttpOnly; SameSite=Lax";
        assert_eq!(h.way_cookie("t"), want);
    }
}
