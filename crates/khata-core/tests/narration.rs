//! Repeating an earlier narration in a new voucher (`Ctrl+R`, `Alt+R`).

use chrono::{DateTime, NaiveDate, Utc};
use khata_core::{Book, Entry, LedgerId, Voucher, VoucherId, VoucherKind};
use rust_decimal_macros::dec;

fn now() -> DateTime<Utc> {
    DateTime::from_timestamp(1_760_000_000, 0).unwrap()
}

fn d(day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 5, day).unwrap()
}

fn ledger(book: &mut Book, name: &str, group: &str) -> LedgerId {
    let group = book.group_by_name(group).unwrap().id;
    book.create_ledger(now(), "u", name, group).unwrap()
}

fn post(book: &mut Book, kind: VoucherKind, day: u32, dr: LedgerId, cr: LedgerId, narration: &str) -> VoucherId {
    let number = (book.active_vouchers().count() + 1).to_string();
    book.post_voucher(now(), "u", Voucher {
        id: VoucherId::new(),
        kind,
        number,
        date: d(day),
        entries: vec![Entry::dr(dr, dec!(500)), Entry::cr(cr, dec!(500))],
        narration: narration.into(),
        cancelled: false, series: None, stock: Vec::new(),
    })
    .unwrap()
}

#[test]
fn the_latest_narration_by_date_then_entry_order() {
    use VoucherKind::{Journal, Payment, Receipt};
    let mut book = Book::new("Narration Co");
    let bank = ledger(&mut book, "Bank", "Bank Accounts");
    let rent = ledger(&mut book, "Rent", "Indirect Expenses");
    let power = ledger(&mut book, "Electricity", "Indirect Expenses");
    let party = ledger(&mut book, "Asha", "Sundry Debtors");

    post(&mut book, Payment, 2, rent, bank, "Rent for May");
    post(&mut book, Payment, 9, power, bank, "Electricity bill, April");
    let same_day = post(&mut book, Payment, 9, power, bank, "Electricity bill, May");
    post(&mut book, Payment, 4, rent, bank, "Entered late, dated earlier");
    post(&mut book, Journal, 12, rent, power, "Rent shared with the power meter");
    post(&mut book, Payment, 20, rent, bank, "   ");
    let cancelled = post(&mut book, Payment, 25, power, bank, "Cancelled");
    book.cancel_voucher(now(), "u", cancelled).unwrap();

    // Ctrl+R: the voucher type. Same date: the later entry. Blank and cancelled ones are skipped.
    assert_eq!(book.last_narration(Some(Payment), None, None), Some("Electricity bill, May"));
    assert_eq!(book.last_narration(Some(Journal), None, None), Some("Rent shared with the power meter"));
    // Alt+R: the ledger, of any type, or of the type too.
    assert_eq!(book.last_narration(None, Some(rent), None), Some("Rent shared with the power meter"));
    assert_eq!(book.last_narration(Some(Payment), Some(rent), None), Some("Entered late, dated earlier"));
    // Altering a voucher: it doesn't repeat itself.
    assert_eq!(book.last_narration(Some(Payment), None, Some(same_day)), Some("Electricity bill, April"));
    // Nothing earlier.
    assert_eq!(book.last_narration(Some(Receipt), None, None), None);
    assert_eq!(book.last_narration(None, Some(party), None), None);
}
