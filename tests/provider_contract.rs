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

// Under an owner scope (spec 015). The synthetic store applies both kinds of marker. The read
// row needs identifiers a test knows, so it is run for the store alone.
scoped_contract!(
    memory_container_scope,
    crate::provider_contract::Memory,
    sammy_core::MarkerKind::Container
);
scoped_contract!(
    memory_mark_scope,
    crate::provider_contract::Memory,
    sammy_core::MarkerKind::Mark
);

// Apple Mail applies a container alone (spec 015, row SA07).
scoped_contract!(
    apple_mail_container_scope,
    crate::apple_stand_in::Apple(|| crate::apple_stand_in::Ascending),
    sammy_core::MarkerKind::Container
);

#[test]
fn q04_the_store_hides_a_read_and_a_preview_under_both_kinds() {
    for kind in [
        sammy_core::MarkerKind::Container,
        sammy_core::MarkerKind::Mark,
    ] {
        provider_contract::q04_a_hidden_identifier_reads_and_previews_as_unknown(
            &provider_contract::Memory,
            kind,
        );
    }
}
