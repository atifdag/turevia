//! Dış giriş hizmetlerinin tabloları. `external` özelliği kapalıyken de kurulurlar; özellik sonradan açılınca
//! kurulu veritabanında eksik tablo kalmaz.\
//! The tables of external sign-in services. They are made even if the feature `external` is off; if it is
//! turned on later no table is missing in an installed database.

#![cfg_attr(not(feature = "external"), allow(dead_code))]

use turevia_db::{Column, Id, Index, Stamp, Table};

use crate::account::ACCOUNTS;

pub(crate) const ID: Column<Id> = Column::new("id");
pub(crate) const TENANT: Column<Option<Id>> = Column::new("tenant");
pub(crate) const NAME: Column<String> = Column::text("name", 120);
pub(crate) const ISSUER: Column<String> = Column::text("issuer", 500);
pub(crate) const CLIENT: Column<String> = Column::text("client", 300);
pub(crate) const SECRET: Column<Option<String>> =
    Column::text("client_secret", 1000).sealed().secret();
pub(crate) const TWO_STEPS: Column<bool> = Column::new("two_steps");
pub(crate) const OPEN: Column<bool> = Column::new("is_open");
pub(crate) const SERVICES: Table = Table::new(
    "turevia_sign_in_services",
    &[
        &ID, &TENANT, &NAME, &ISSUER, &CLIENT, &SECRET, &TWO_STEPS, &OPEN,
    ],
)
.indexes(&[Index::on(&["tenant"])]);

pub(crate) const SERVICE: Column<Id> = Column::new("service").links(&SERVICES);
/// Kişinin hizmetteki numarası.\
/// The number of the person in the service.
pub(crate) const SUBJECT: Column<String> = Column::text("subject", 255).personal();
pub(crate) const ACCOUNT: Column<Id> = Column::new("account").links(&ACCOUNTS).person();
/// Hizmetin verdiği adres; yalnız kişiye göstermek için.\
/// The address the service gave; only to show it to the person.
pub(crate) const EMAIL: Column<Option<String>> = Column::text("email", 254).personal();
pub(crate) const ADDED: Column<Stamp> = Column::new("added");
pub(crate) const IDENTITIES: Table = Table::new(
    "turevia_identities",
    &[&ID, &SERVICE, &SUBJECT, &ACCOUNT, &EMAIL, &ADDED],
)
.indexes(&[Index::unique(&["service", "subject"])]);

/// Hizmete gidip henüz dönmeyenler.\
/// Those who went to the service and have not come back yet.
pub(crate) const KEY: Column<String> = Column::text("trip_key", 64);
pub(crate) const PLACE: Column<String> = Column::text("place", 36);
pub(crate) const STAY: Column<bool> = Column::new("stay");
pub(crate) const BACK: Column<String> = Column::text("back", 1000);
/// Kimliğin ekleneceği hesap veya kabul edilecek davet; ikisi de yoksa giriştir.\
/// The account the identity is added to or the invitation to be accepted; if there is neither it is a
/// sign-in.
pub(crate) const ADDS: Column<Option<Id>> = Column::new("account").person();
pub(crate) const INVITE: Column<Option<Id>> = Column::new("invite");
pub(crate) const ENDS: Column<Stamp> = Column::new("ends");
pub(crate) const TRIPS: Table = Table::new(
    "turevia_sign_in_trips",
    &[&KEY, &SERVICE, &PLACE, &STAY, &BACK, &ADDS, &INVITE, &ENDS],
)
.key(&["trip_key"])
.indexes(&[Index::on(&["ends"])]);
