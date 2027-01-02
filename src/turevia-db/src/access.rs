use std::fmt;

use crate::{Common, Db, Result, Row, Scope, Select, TenantDb, TenantWork, Tenanted, Work, Write};

/// [`Db`] ile [`TenantDb`]'nin ortak yanı. Hem kurumlu hem kurumsuz uygulamada çalışacak bir parça
/// yazarken kullanılır; uygulamanın kendisi ikisinden birini doğrudan kullanır.\
/// What [`Db`] and [`TenantDb`] have in common. It is used for writing a part that works both in an app
/// with tenants and in one without; the app itself uses one of the two directly.
pub trait Access: Clone + fmt::Debug + Send + Sync + sealed::Sealed + 'static {
    /// Ulaştığı tabloların türü.\
    /// The kind of tables it reaches.
    type Scope: Scope;
    /// Birlikte yapılan işinin türü.\
    /// The type of its work done together.
    type Work: Together<Scope = Self::Scope>;

    /// [`Db::read`] gibi.\
    /// Like [`Db::read`].
    fn read(&self, select: &Select<Self::Scope>) -> impl Future<Output = Result<Vec<Row>>> + Send;

    /// [`Db::first`] gibi.\
    /// Like [`Db::first`].
    fn first(
        &self,
        select: &Select<Self::Scope>,
    ) -> impl Future<Output = Result<Option<Row>>> + Send;

    /// [`Db::count_to`] gibi.\
    /// Like [`Db::count_to`].
    fn count_to(
        &self,
        select: &Select<Self::Scope>,
        most: u64,
    ) -> impl Future<Output = Result<u64>> + Send;

    /// [`Db::run`] gibi.\
    /// Like [`Db::run`].
    fn run(&self, write: &Write<Self::Scope>) -> impl Future<Output = Result<u64>> + Send;
}

/// [`Work`] ile [`TenantWork`]'ün ortak yanı.\
/// What [`Work`] and [`TenantWork`] have in common.
pub trait Together: fmt::Debug + Send + sealed::Sealed + 'static {
    /// Ulaştığı tabloların türü.\
    /// The kind of tables it reaches.
    type Scope: Scope;

    /// [`Work::run`] gibi.\
    /// Like [`Work::run`].
    fn run(&mut self, write: &Write<Self::Scope>) -> impl Future<Output = Result<u64>> + Send;

    /// [`Work::commit`] gibi.\
    /// Like [`Work::commit`].
    fn commit(self) -> impl Future<Output = Result<()>> + Send;
}

macro_rules! shared {
    ($db:ident, $work:ident, $scope:ident) => {
        impl Access for $db {
            type Scope = $scope;
            type Work = $work;

            async fn read(&self, select: &Select<$scope>) -> Result<Vec<Row>> {
                Self::read(self, select).await
            }

            async fn first(&self, select: &Select<$scope>) -> Result<Option<Row>> {
                Self::first(self, select).await
            }

            async fn count_to(&self, select: &Select<$scope>, most: u64) -> Result<u64> {
                Self::count_to(self, select, most).await
            }

            async fn run(&self, write: &Write<$scope>) -> Result<u64> {
                Self::run(self, write).await
            }
        }

        impl Together for $work {
            type Scope = $scope;

            async fn run(&mut self, write: &Write<$scope>) -> Result<u64> {
                Self::run(self, write).await
            }

            async fn commit(self) -> Result<()> {
                Self::commit(self).await
            }
        }

        impl sealed::Sealed for $db {}
        impl sealed::Sealed for $work {}
    };
}

shared!(Db, Work, Common);
shared!(TenantDb, TenantWork, Tenanted);

mod sealed {
    pub trait Sealed {}
}
