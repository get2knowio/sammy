//! Reads the text of a synthetic bodies document (the format of `fixtures/mail/bodies.json`)
//! into the bodies of a [`MemoryStore`]. It takes text: nothing here opens a file. It is as
//! strict as [`crate::store_file`], and its errors name a defect and a position and repeat no
//! text of the document.

use sammy_core::MessageId;
use sammy_mail_memory::{MemoryStore, StoreError};

use crate::store_file::{Node, Object, StoreDefect, StoreFileError, fail, list_of, parse, text_of};

/// One entry: a message's identifier and its body.
fn entry(node: &Node, path: &str) -> Result<(MessageId, String), StoreFileError> {
    let object = Object::new(node, path, &["id", "body"])?;
    let id = object.text("id")?;
    let id = MessageId::parse(&id)
        .ok_or_else(|| fail(StoreDefect::BadMessageId, &object.path_of("id")))?;
    let body = text_of(object.required("body")?, &object.path_of("body"))?;
    Ok((id, body))
}

/// Reads and checks a bodies document and gives `store` with its bodies. The first failure is
/// the error and nothing is loaded.
pub fn load(text: &str, store: &MemoryStore) -> Result<MemoryStore, StoreFileError> {
    let tree = parse(text)?;
    let document = Object::new(&tree, "", &["schema", "bodies"])?;
    match document.required("schema")? {
        Node::Whole(1) => {}
        Node::Whole(_) => return Err(fail(StoreDefect::UnsupportedSchema, "/schema")),
        _ => return Err(fail(StoreDefect::WrongType, "/schema")),
    }
    let bodies = list_of(document.required("bodies")?, "/bodies", entry)?;
    store.clone().with_bodies(bodies).map_err(|error| {
        let path = match error {
            StoreError::BodyWithoutMessage { index } | StoreError::RepeatedBody { index } => {
                format!("/bodies/{index}")
            }
            // Attaching bodies checks nothing else.
            StoreError::RepeatedMailbox { .. }
            | StoreError::MessageOutsideMailboxes { .. }
            | StoreError::RepeatedMessageId { .. } => String::new(),
        };
        fail(StoreDefect::Inconsistent, &path)
    })
}
