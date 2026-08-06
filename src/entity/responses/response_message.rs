use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResponseMessage {
    ProcessComplete,
    CreatedSuccessfully,
    NotFound,
    ServerError,
    BadRequest,
    WrongCredentials,
    PermissionDenied,
    TokenNotProvided,
    InvalidToken,
    UserNoLongerExists,
    EmptyPassword,
    HashingError,
    InvalidHashFormat,
    DatabaseError,
    UniqueConstraintViolation,
    PasswordTooShort(usize),
    PasswordTooLong(usize),
}

impl ResponseMessage {
    pub fn message(&self) -> String {
        match self {
            Self::ProcessComplete => {
                "اكتملت العملية بنجاح.".to_string()
            }
            Self::CreatedSuccessfully => {
                "تم إنشاء السجل بنجاح.".to_string()
            }
            Self::NotFound => {
                "المورد غير موجود.".to_string()
            }
            Self::ServerError => {
                "حدث خطأ داخلي في الخادم.".to_string()
            }
            Self::BadRequest => {
                "الطلب غير صالح.".to_string()
            }
            Self::WrongCredentials => {
                "البريد الإلكتروني أو كلمة المرور غير صحيحة.".to_string()
            }
            Self::PermissionDenied => {
                "ليس لديك صلاحية لتنفيذ هذا الإجراء.".to_string()
            }
            Self::TokenNotProvided => {
                "رمز المصادقة غير موجود.".to_string()
            }
            Self::InvalidToken => {
                "رمز المصادقة غير صالح أو منتهي الصلاحية.".to_string()
            }
            Self::UserNoLongerExists => {
                "المستخدم لم يعد موجودًا.".to_string()
            }
            Self::EmptyPassword => {
                "لا يمكن أن تكون كلمة المرور فارغة.".to_string()
            }
            Self::HashingError => {
                "حدث خطأ أثناء تشفير كلمة المرور.".to_string()
            }
            Self::InvalidHashFormat => {
                "تنسيق كلمة المرور المشفرة غير صالح.".to_string()
            }
            Self::DatabaseError => {
                "حدث خطأ أثناء التعامل مع قاعدة البيانات.".to_string()
            }
            Self::UniqueConstraintViolation => {
                "هذا السجل موجود بالفعل.".to_string()
            }
            Self::PasswordTooShort(minimum) => {
                format!(
                    "يجب أن تتكون كلمة المرور من {} أحرف على الأقل.",
                    minimum
                )
            }
            Self::PasswordTooLong(maximum) => {
                format!(
                    "يجب ألا يتجاوز طول كلمة المرور {} حرفًا.",
                    maximum
                )
            }
        }
    }
}

impl fmt::Display for ResponseMessage {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message())
    }
}

impl From<ResponseMessage> for String {
    fn from(message: ResponseMessage) -> Self {
        message.to_string()
    }
}