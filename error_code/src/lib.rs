pub use error_code_derive::ToErrorInfo;
use std::{
    fmt::{Debug, Display},
    str::FromStr,
};

pub struct ErrorInfo<T> {
    pub app_code: T,
    pub code: &'static str,
    pub client_msg: &'static str,
    pub server_msg: String,
}
impl<T> ErrorInfo<T>
where
    T: std::str::FromStr,
{
    pub fn try_new(
        app_code: &'static str,
        code: &'static str,
        client_msg: &'static str,
        server_msg: impl Display,
    ) -> Result<Self, T::Err> {
        Ok(Self {
            app_code: T::from_str(app_code)?,
            code,
            client_msg,
            server_msg: server_msg.to_string(),
        })
    }
}

pub trait ToErrorInfo {
    type T: FromStr;
    fn to_error_info(&self) -> Result<ErrorInfo<Self::T>, <Self::T as FromStr>::Err>;
}
impl<T> Debug for ErrorInfo<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let server_msg = if self.server_msg.is_empty() {
            self.client_msg.to_string()
        } else {
            self.server_msg.clone()
        };

        write!(f, "[{}] {}", self.code, server_msg)
    }
}
impl<T> Display for ErrorInfo<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.code, self.client_msg)
    }
}
