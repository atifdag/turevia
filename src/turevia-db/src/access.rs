use std::fmt;

use crate::{
    Common, Db, Id, Result, Row, Scope, Select, TenantDb, TenantWork, Tenanted, Work, Write,
};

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

    /// Adına çalışılan kurum; kurum ayrımı yoksa `None`.\
    /// The tenant in whose name the work is done; `None` if tenants are not separated.
    fn owner(&self) -> Option<Id>;

    /// [`Db::begin`] gibi.\
    /// Like [`Db::begin`].
    fn begin(&self) -> impl Future<Output = Result<Self::Work>> + Send;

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

    /// [`Work::read`] gibi.\
    /// Like [`Work::read`].
    fn read(
        &mut self,
        select: &Select<Self::Scope>,
    ) -> impl Future<Output = Result<Vec<Row>>> + Send;

    /// [`Work::run`] gibi.\
    /// Like [`Work::run`].
    fn run(&mut self, write: &Write<Self::Scope>) -> impl Future<Output = Result<u64>> + Send;

    /// [`Work::insert_all`] gibi.\
    /// Like [`Work::insert_all`].
    fn insert_all(
        &mut self,
        rows: &[Write<Self::Scope>],
    ) -> impl Future<Output = Result<u64>> + Send;

    /// [`Work::commit`] gibi.\
    /// Like [`Work::commit`].
    fn commit(self) -> impl Future<Output = Result<()>> + Send;
}

macro_rules! shared {
    ($db:ident, $work:ident, $scope:ident, $owner:expr) => {
        impl Access for $db {
            type Scope = $scope;
            type Work = $work;

            fn owner(&self) -> Option<Id> {
                let owner: fn(&Self) -> Option<Id> = $owner;
                owner(self)
            }

            async fn begin(&self) -> Result<$work> {
                Self::begin(self).await
            }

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

            async fn read(&mut self, select: &Select<$scope>) -> Result<Vec<Row>> {
                Self::read(self, select).await
            }

            async fn insert_all(&mut self, rows: &[Write<$scope>]) -> Result<u64> {
                Self::insert_all(self, rows).await
            }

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

shared!(Db, Work, Common, |_| None);
shared!(TenantDb, TenantWork, Tenanted, |db| Some(db.tenant().id()));

mod sealed {
    pub trait Sealed {}
}
