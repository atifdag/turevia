use std::fmt;

/// Bir tablonun kayıtlarının kime ait olduğu: [`Common`] veya [`Tenanted`].\
/// Whom the records of a table belong to: [`Common`] or [`Tenanted`].
pub trait Scope: Copy + fmt::Debug + Send + Sync + sealed::Sealed + 'static {
    #[doc(hidden)]
    const OWNED: bool;
}

/// Kurumlara ayrılmayan kayıtlar. [`Db`](crate::Db) ile okunur ve yazılır.\
/// Records that are not separated by tenant. They are read and written with [`Db`](crate::Db).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Common {}

/// Bir kuruma ait kayıtlar. Yalnız o kurumun adına açılan [`TenantDb`](crate::TenantDb) ile okunur ve
/// yazılır.\
/// Records that belong to a tenant. They are read and written only with the
/// [`TenantDb`](crate::TenantDb) opened in the name of that tenant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tenanted {}

impl Scope for Common {
    const OWNED: bool = false;
}

impl Scope for Tenanted {
    const OWNED: bool = true;
}

pub(crate) mod sealed {
    pub trait Sealed {}
    impl Sealed for super::Common {}
    impl Sealed for super::Tenanted {}
}
