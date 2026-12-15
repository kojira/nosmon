/// Declares a closed set of part variants with index helpers used by the genome,
/// the renderer and the sheet CLI.
macro_rules! variants {
    ($(#[$m:meta])* $name:ident { $($v:ident),+ $(,)? }) => {
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum $name { $($v),+ }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$v),+];
            pub const COUNT: usize = Self::ALL.len();

            pub fn index(self) -> usize {
                self as usize
            }

            pub fn from_index(i: usize) -> Self {
                Self::ALL[i % Self::COUNT]
            }

            pub fn name(self) -> &'static str {
                match self { $($name::$v => stringify!($v)),+ }
            }

            /// Case-insensitive lookup by variant name.
            pub fn parse(s: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|v| v.name().eq_ignore_ascii_case(s))
            }
        }
    };
}
pub(crate) use variants;
