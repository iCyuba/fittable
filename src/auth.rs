use axum::{
    extract::FromRequestParts,
    http::{HeaderValue, StatusCode, header::WWW_AUTHENTICATE},
    response::{IntoResponse, Response},
};
use axum_extra::{
    TypedHeader,
    headers::{Authorization, authorization::Basic},
    typed_header::TypedHeaderRejection,
};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct Credentials {
    pub username: String,
    pub token: Uuid,
}

type Base = TypedHeader<Authorization<Basic>>;

impl<S> FromRequestParts<S> for Credentials
where
    S: Send + Sync,
{
    type Rejection = BasicAuthRejection;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let TypedHeader(Authorization(basic)) = Base::from_request_parts(parts, state).await?;

        let username = urlencoding::encode(basic.username()).into_owned();
        let token = basic.password().parse()?;

        Ok(Credentials { username, token })
    }
}

#[derive(Debug, Error)]
pub enum BasicAuthRejection {
    #[error(transparent)]
    Uuid(#[from] uuid::Error),

    #[error(transparent)]
    TypedHeader(#[from] TypedHeaderRejection),
}

impl IntoResponse for BasicAuthRejection {
    fn into_response(self) -> Response {
        let mut res = match self {
            BasicAuthRejection::TypedHeader(rej) => {
                let missing = rej.is_missing();
                let mut res = rej.into_response();

                if missing {
                    res.headers_mut().insert(
                        WWW_AUTHENTICATE,
                        HeaderValue::from_static("Basic realm=\"Calendar\""),
                    );
                }

                res
            }

            BasicAuthRejection::Uuid(uuid) => uuid.to_string().into_response(),
        };

        *res.status_mut() = StatusCode::UNAUTHORIZED;

        res
    }
}
