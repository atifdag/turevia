use std::ops::Deref;

use turevia_db::{Db, Schema};

/// Bir sınama için açılan, tabloları kurulmuş boş veritabanı. `Db` gibi kullanılır.\
/// An empty database opened for a test, with its tables made. It is used like a `Db`.
///
/// ```
/// use turevia_db::{Column, Id, Schema, Table};
/// use turevia_testing::TestDatabase;
///
/// const ID: Column<Id> = Column::new("id");
/// const CUSTOMERS: Table = Table::new("customers", &[&ID]);
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() {
/// let db = TestDatabase::memory(&Schema::new("shop", &[&CUSTOMERS])).await;
/// assert_eq!(db.count(&CUSTOMERS.select()).await.unwrap(), 0);
/// # }
/// ```
#[derive(Debug)]
pub struct TestDatabase {
    db: Db,
    /// Sunucudaki veritabanını silen komut ve onu çalıştıran bağlantı.\
    /// The command that deletes the database on the server and the connection that runs it.
    #[cfg(any(feature = "postgres", feature = "sqlserver"))]
    end: Option<(Db, &'static str)>,
}

impl Deref for TestDatabase {
    type Target = Db;

    fn deref(&self) -> &Db {
        &self.db
    }
}

impl TestDatabase {
    /// Bellekte duran SQLite veritabanı; sunucu istemez ve sınama bitince silinir.\
    /// An SQLite database in memory; it needs no server and is gone when the test ends.
    ///
    /// # Panics
    ///
    /// Tablolar kurulamazsa durur.\
    /// Stops if the tables cannot be made.
    pub async fn memory(schema: &Schema) -> Self {
        let all = Self {
            db: turevia_sqlite::memory(),
            #[cfg(any(feature = "postgres", feature = "sqlserver"))]
            end: None,
        };
        schema.upgrade(&all.db).await.expect("tablolar kurulmalı");
        all
    }

    /// Verilen sunucuda yeni adla açılan boş veritabanı; `address`, veritabanı açma yetkisi olan
    /// yöneticinin adresidir ve `postgres://` veya `sqlserver://` ile başlar. Bırakılınca silinir.\
    /// An empty database made with a new name on the given server; `address` is the address of an
    /// administrator who may make databases and starts with `postgres://` or `sqlserver://`. It is
    /// deleted when it is let go.
    ///
    /// # Panics
    ///
    /// Adres okunamazsa, sunucuya ulaşılamazsa veya tablolar kurulamazsa durur.\
    /// Stops if the address cannot be read, the server cannot be reached or the tables cannot be made.
    #[cfg(any(feature = "postgres", feature = "sqlserver"))]
    pub async fn server(address: &str, schema: &Schema) -> Self {
        use turevia_db::{Address, Id, Options, Sql};

        type Open = fn(&Address, Options) -> turevia_db::Result<Db>;
        let (port, open, end): (u16, Open, &str) = match address.split(':').next() {
            #[cfg(feature = "postgres")]
            Some("postgres") => (
                turevia_postgres::PORT,
                turevia_postgres::open,
                "DROP DATABASE {name} WITH (FORCE)",
            ),
            #[cfg(feature = "sqlserver")]
            Some("sqlserver") => (
                turevia_sqlserver::PORT,
                turevia_sqlserver::open,
                "ALTER DATABASE {name} SET SINGLE_USER WITH ROLLBACK IMMEDIATE; DROP DATABASE {name}",
            ),
            _ => panic!("bu veritabanının özelliği açık değil"),
        };
        let server = Address::parse(address, port).expect("adres okunmalı");
        let admin = open(&server, Options::default().connections(1)).expect("sunucu açılmalı");
        let name = format!("turevia_test_{}", Id::new().to_string().replace('-', ""));
        // Komutun yazısı sabit olmalıdır; sınama kısa sürdüğü için bellekte kalması önemsizdir.
        // The text of a command must be fixed; it does not matter that it stays in memory, because a
        // test is short.
        let make: &'static str = format!("CREATE DATABASE {name}").leak();
        admin
            .run_sql(&Sql::new(make))
            .await
            .expect("veritabanı açılmalı");
        let end: &'static str = end.replace("{name}", &name).leak();
        let own = Address { name, ..server };
        let all = Self {
            db: open(&own, Options::default()).expect("veritabanı açılmalı"),
            end: Some((admin, end)),
        };
        schema.upgrade(&all.db).await.expect("tablolar kurulmalı");
        all
    }
}

#[cfg(any(feature = "postgres", feature = "sqlserver"))]
impl Drop for TestDatabase {
    fn drop(&mut self) {
        let Some((admin, end)) = self.end.take() else {
            return;
        };
        // Sınama durmuşsa da silinsin diye ayrı bir iş parçacığında, kendi çalıştırıcısıyla yapılır.
        // It is done in a thread of its own with its own runtime, so that the database is deleted even
        // if the test has stopped.
        let work = std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?;
            let admin = admin.separate(turevia_db::Options::default().connections(1));
            let done = runtime.block_on(admin.run_sql(&turevia_db::Sql::new(end)));
            done.map(|_| ()).map_err(std::io::Error::other)
        });
        match work.join() {
            Ok(Ok(())) => {}
            Ok(Err(error)) => eprintln!("turevia-testing: veritabanı silinemedi: {error}"),
            Err(_) => eprintln!("turevia-testing: veritabanı silinemedi"),
        }
    }
}
