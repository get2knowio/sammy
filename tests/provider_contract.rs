//! One contract suite, run against every provider (spec 007, scenario-matrix.md §2).

mod support;

#[macro_use]
#[path = "support/provider_contract.rs"]
mod provider_contract;

#[path = "support/apple_stand_in.rs"]
mod apple_stand_in;

#[path = "support/outlook_stand_in.rs"]
mod outlook_stand_in;

contract!(memory, crate::provider_contract::Memory);
contract!(
    apple_mail_ascending,
    crate::apple_stand_in::Apple(|| crate::apple_stand_in::Ascending)
);
contract!(
    apple_mail_descending,
    crate::apple_stand_in::Apple(|| crate::apple_stand_in::Descending)
);
contract!(
    outlook_ascending,
    crate::outlook_stand_in::Outlook(|| crate::outlook_stand_in::Ascending)
);
contract!(
    outlook_descending,
    crate::outlook_stand_in::Outlook(|| crate::outlook_stand_in::Descending)
);
