use std::error::Error;

use tracing::{error, info, warn};
use turevia_api::Report;
use turevia_validation::{Fault, Kind};

use crate::current_request;

/// Hatanın ayrıntısını günlüğe yazar ve kullanıcıya gidecek sade hâlini verir. Yanıta yalnız tür ve
/// hata kodu girer; kod, çalışan isteğin numarasıdır.\
/// Writes the details of an error to the log and gives the plain form that goes to the user. Only the
/// kind and the error code enter the response; the code is the number of the running request.
///
/// ```
/// use turevia_log::fault;
/// use turevia_validation::Kind;
///
/// let inner = std::io::Error::other("table orders is locked");
/// let answer = fault(Kind::Unexpected, &inner);
/// assert!(!answer.to_string().contains("orders"));
/// ```
#[must_use]
pub fn fault(kind: Kind, cause: &(dyn Error + 'static)) -> Fault {
    let id = kind.id();
    match kind {
        Kind::Unexpected => error!(cause, "fault: {id}"),
        Kind::Temporary => warn!(cause, "fault: {id}"),
        _ => info!(cause, "fault: {id}"),
    }
    let mut fault = Fault::new(kind);
    fault.code = current_request();
    fault
}

/// Cihazdan gelen hata bildirimini günlüğe yazar. Satır, kullanıcının gördüğü kodla bulunur.\
/// Writes an error report that came from a device to the log. The line is found with the code the
/// user saw.
pub fn write_report(report: &Report) {
    error!(
        target: "device",
        request = report.code,
        app = report.app,
        place = report.place,
        device_time = report.time,
        "{}", report.text
    );
}
