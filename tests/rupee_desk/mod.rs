use bitcoin_buddy::application::Bb;
use bitcoin_buddy::domain::currency::Currency;

use crate::support::Folder;

/// A desk where P2 picked rupees.
pub fn open(folder: &Folder) -> Bb {
    let mut bb = Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap();
    bb.set_desk_currency(Currency::Rupees).unwrap();
    bb
}
