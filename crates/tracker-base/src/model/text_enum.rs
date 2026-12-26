//! Enums stored as text in the database.

/// Generates `as_str` / `parse` for an enum mapped to a DB `TEXT` column.
#[macro_export]
macro_rules! db_text_enum {
    ($ty:ident { $($variant:ident => $text:literal),+ $(,)? }) => {
        impl $ty {
            /// Every variant, in declaration order.
            pub const ALL: &'static [$ty] = &[$($ty::$variant),+];

            /// The value stored in the database.
            pub const fn as_str(self) -> &'static str {
                match self {
                    $($ty::$variant => $text),+
                }
            }

            /// Parses the database value.
            pub fn parse(s: &str) -> $crate::error::Result<Self> {
                match s {
                    $($text => Ok($ty::$variant),)+
                    _ => Err($crate::error::Error::Invariant(format!(
                        concat!("unknown ", stringify!($ty), " value (len {})"),
                        s.len()
                    ))),
                }
            }
        }
    };
}

pub(crate) use db_text_enum;
