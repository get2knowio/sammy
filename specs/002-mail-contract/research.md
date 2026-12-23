# Research: Prove the Mail Contract Works Across Platforms

**Feature**: `specs/002-mail-contract` | **Date**: 2026-12-23 | **Spec**: [spec.md](./spec.md)

This file records what was read while planning, what each source documents, what was only
inferred, and the planning decisions that follow. It feeds `docs/decisions/02-mail.md`; it is not
that document and reaches no verdict.

## How to read the labels

| Label | Meaning |
| --- | --- |
| **Observed** | Seen directly in this run. Only facts about this repository, about retrieval, and about commands run here qualify. |
| **Documented** | A retrieved source states it. Quoted or closely paraphrased, with the source ID. |
| **Inferred** | A conclusion drawn here. No source states it. |
| **Untested** | Nobody observed it in this run, and no retrieved source states it. |
| **Not retrieved** | The source could not be opened. Nothing is attributed to it. |

No mail application was installed, run or signed in to. This run was on Linux with no macOS or
Windows host. Nothing below about Apple Mail, Outlook, AppleScript or the Outlook object model is
"observed" behaviour.

## Prerequisite: the trust decision

`docs/decisions/01-trust.md` was read in full (observed). It is on this branch because
`002-mail-contract` is built on `001-trust-boundary`, which is not yet merged to `main`
(observed: `git log` shows the spec 001 commit below this branch's work). Its closing section
leaves a decision open for the maintainer: "accept TM-L as the local threat model". This feature
proceeds on the recorded assumption that the decision stands as written.

What this feature takes from it, and what would change if it changed:

| From 01-trust.md | Used here for | If it changed |
| --- | --- | --- |
| One shared local profile for every local caller (sections 7, 12c) | A request carries no caller identity; alias bindings and message IDs belong to the profile | Per-client profiles would make IDs and bindings per client. The search rules would not change. |
| A model-supplied name selects nothing (section 12b) | No argument names an account, a folder or a caller; the alias is resolved only through the owner's binding | None foreseen. |
| Returned text is untrusted (section 10e) | The instruction-like fixture; FR-017 | None foreseen. |
| "Permitted result fields: subjects, senders, dates, opaque IDs" (sections 6, 9) | The four result fields | A different field set would change FR-010 and the fixtures. |
| MCP authority is revision 2026-07-28; protocol sessions are gone and requests are stateless (section 3) | An ID's lifetime cannot be tied to a protocol session | An older revision would permit, not require, session-scoped IDs. |
| F1 has a separate remote profile (section 9) | IDs and bindings do not cross profiles | None for the local contract. |

## Source register

### Retrieved in this run

Retrieval was on 2026-12-23 (UTC). "SHA-256" is the first 16 hex digits of the hash of the file
as fetched.

**Apple.** `developer.apple.com` was reachable (observed). Reference pages there are drawn by
script from a data file on the same host; the data file was read, not the rendered page. The
"archive" pages are static HTML and were read directly. Apple marks the archive pages as no
longer updated (observed in the page header: "Documentation Archive").

| ID | Source | URL read | SHA-256 | Role |
| --- | --- | --- | --- | --- |
| A1 | Information Property List, `NSAppleEventsUsageDescription` | <https://developer.apple.com/tutorials/data/documentation/bundleresources/information-property-list/nsappleeventsusagedescription.json> (page: <https://developer.apple.com/documentation/bundleresources/information-property-list/nsappleeventsusagedescription>) | `c81e62c46dd280ca` | primary |
| A2 | Entitlements, "Apple Events Entitlement" (`com.apple.security.automation.apple-events`) | <https://developer.apple.com/tutorials/data/documentation/bundleresources/entitlements/com.apple.security.automation.apple-events.json> | `fa13db22efba0cb0` | primary |
| A3 | Security, "Hardened Runtime" | <https://developer.apple.com/tutorials/data/documentation/security/hardened-runtime.json> | `799ccc6382dfe13d` | secondary |
| A4 | AppleScript Language Guide, "Reference Forms" (archive) | <https://developer.apple.com/library/archive/documentation/AppleScript/Conceptual/AppleScriptLangGuide/reference/ASLR_reference_forms.html> | `acfd577d4cd99a95` | primary |
| A5 | AppleScript Language Guide, "Operators Reference" (archive) | <https://developer.apple.com/library/archive/documentation/AppleScript/Conceptual/AppleScriptLangGuide/reference/ASLR_operators.html> | `abb5c094f99671ba` | primary |
| A6 | AppleScript Language Guide, "Control Statements Reference" (archive) | <https://developer.apple.com/library/archive/documentation/AppleScript/Conceptual/AppleScriptLangGuide/reference/ASLR_control_statements.html> | `13199efe6f8d2eed` | secondary |
| A7 | AppleScript Language Guide, "Class Reference" (archive) | <https://developer.apple.com/library/archive/documentation/AppleScript/Conceptual/AppleScriptLangGuide/reference/ASLR_classes.html> | `ee18e86312e424b8` | secondary |
| A8 | Technical Q&A QA1888, "Sandboxing and Automation in OS X" (archive, last revised 2015-05-23) | <https://developer.apple.com/library/archive/qa/qa1888/_index.html> | `2984577e113679f8` | secondary |
| A9 | Entitlement Key Reference, "Enabling App Sandbox" (archive) | <https://developer.apple.com/library/archive/documentation/Miscellaneous/Reference/EntitlementKeyReference/Chapters/EnablingAppSandbox.html> | `24d3c018b85ccd9a` | secondary |
| A10 | Entitlement Key Reference, "App Sandbox Temporary Exception Entitlements" (archive) | <https://developer.apple.com/library/archive/documentation/Miscellaneous/Reference/EntitlementKeyReference/Chapters/AppSandboxTemporaryExceptionEntitlements.html> | `b8b486186fe296fc` | secondary |
| A11 | "Scripting Bridge" framework overview | <https://developer.apple.com/tutorials/data/documentation/scriptingbridge.json> | `c5c8d33373e65922` | secondary |

Two further Apple pages were downloaded and not read (the Mac Automation Scripting Guide index
and Technical Q&A QA1802). Nothing is attributed to them.

**Microsoft.** `learn.microsoft.com` and `support.microsoft.com` were refused by this session's
network policy (observed: proxy 403; the fetch tool could not resolve the hosts). The text was
read from Microsoft's public documentation source repositories instead, so the status of every
row below is "retrieved from mirror".

**Caveat (inferred, not verified):** that these repositories are the source of the published
pages, that the published pages currently say the same, and that the "expected published URL"
follows from the repository path, are assumptions. No published page was compared.

M1 to M24 are files of <https://github.com/MicrosoftDocs/VBA-Docs> at commit
`98410e36dbec545ad507cbca370a13c1b948b881`. The URL read is
`https://raw.githubusercontent.com/MicrosoftDocs/VBA-Docs/98410e36dbec545ad507cbca370a13c1b948b881/` followed by the path.
The expected published URL is `https://learn.microsoft.com/office/vba/` followed by the path in
lower case without `.md` (not opened).

| ID | Source (page title) | Path in the repository | SHA-256 | Role |
| --- | --- | --- | --- | --- |
| M1 | Security Behavior of the Outlook Object Model | `outlook/How-to/Security/security-behavior-of-the-outlook-object-model.md` | `ef47f5f6fb0e0a34` | primary |
| M2 | Protected Properties and Methods | `outlook/How-to/Security/protected-properties-and-methods.md` | `55cd949fbf8b33a1` | primary |
| M3 | Outlook Object Model Security Warnings | `outlook/How-to/Security/outlook-object-model-security-warnings.md` | `d429d6de9b054ad3` | primary |
| M4 | Filtering Items Using a String Comparison | `outlook/How-to/Search-and-Filter/filtering-items-using-a-string-comparison.md` | `6bc18d96223d7a50` | primary |
| M5 | Folder.GetTable method | `api/Outlook.Folder.GetTable.md` | `18f36366162184ca` | primary |
| M6 | Table object | `api/Outlook.Table.md` | `a39266a0bf811761` | primary |
| M7 | Default Properties Displayed in a Table Object | `outlook/How-to/Search-and-Filter/default-properties-displayed-in-a-table-object.md` | `54c6636ff83a74b1` | secondary |
| M8 | Unsupported Properties in a Table Object or Table Filter | `outlook/How-to/Search-and-Filter/unsupported-properties-in-a-table-object-or-table-filter.md` | `7ac0d9d7cbdc4232` | secondary |
| M9 | Factors Affecting Property Value Representation in the Table and View Classes | `outlook/How-to/Search-and-Filter/factors-affecting-property-value-representation-in-the-table-and-view-classes.md` | `0ccc77454f55fadd` | secondary |
| M10 | Table.Sort method | `api/Outlook.Table.Sort.md` | `acb3ca42b7374601` | secondary |
| M11 | MailItem.EntryID property | `api/Outlook.MailItem.EntryID.md` | `2c3bad68e4a7a833` | primary |
| M12 | Working with EntryIDs and StoreIDs | `outlook/How-to/Items-Folders-and-Stores/working-with-entryids-and-storeids.md` | `243a7b8a23aaede0` | secondary |
| M13 | MailItem.UnRead property | `api/Outlook.MailItem.UnRead.md` | `9ec2126a592e9a00` | primary |
| M14 | MailItem.ReceivedTime property | `api/Outlook.MailItem.ReceivedTime.md` | `fe22362419f9bc07` | secondary |
| M15 | MailItem.Subject property | `api/Outlook.MailItem.Subject.md` | `0a2e90cd9d1cc0af` | secondary |
| M16 | MailItem.SenderName property | `api/Outlook.MailItem.SenderName.md` | `52e2f9bb864436df` | secondary |
| M17 | Store object | `api/Outlook.Store.md` | `df35546429249efe` | secondary |
| M18 | NameSpace.Stores property | `api/Outlook.NameSpace.Stores.md` | `429658386a370f76` | secondary |
| M19 | Account.DeliveryStore property | `api/Outlook.Account.DeliveryStore.md` | `393c3bf8c76e50ea` | secondary |
| M20 | Store.GetDefaultFolder method | `api/Outlook.Store.GetDefaultFolder.md` | `90462089c0859b20` | secondary |
| M21 | NameSpace.GetItemFromID method | `api/Outlook.NameSpace.GetItemFromID.md` | `05cbce6d1cf093b0` | secondary |
| M22 | NameSpace.Logon method | `api/Outlook.NameSpace.Logon.md` | `9635e3b647d6715b` | secondary |
| M23 | Items.Restrict method | `api/Outlook.Items.Restrict.md` | `ba69b9dd85c94b01` | secondary |
| M24 | Columns.Add method | `api/Outlook.Columns.Add.md` | `9be5df61de0bb2a7` | secondary |

| ID | Source | URL read | SHA-256 | Expected published URL (not opened) | Role |
| --- | --- | --- | --- | --- | --- |
| M25 | "Develop Outlook add-ins for the new Outlook on Windows" (`ms.date` 06/23/2026) | <https://raw.githubusercontent.com/OfficeDev/office-js-docs-pr/d1739b58867ca66aead7f28a4f06cbf3f9b20044/docs/outlook/one-outlook.md> | `c1f5bc7ae4b0b9f2` | <https://learn.microsoft.com/office/dev/add-ins/outlook/one-outlook> | primary for new Outlook |

**JMAP and MCP.**

| ID | Source | URL read | SHA-256 | Published URL (not opened) | Role |
| --- | --- | --- | --- | --- | --- |
| J1 | RFC 8621, "The JSON Meta Application Protocol (JMAP) for Mail", as the XML file kept in the JMAP authors' repository | <https://raw.githubusercontent.com/jmapio/jmap/9bef30e3ccfca0edfbe99779832cea499fb2211b/rfc/src/rfc8621.xml> | `6d654e90452e9cf9` | <https://www.rfc-editor.org/rfc/rfc8621> | vocabulary only |
| J2 | RFC 8620, "The JSON Meta Application Protocol (JMAP)", same repository | <https://raw.githubusercontent.com/jmapio/jmap/9bef30e3ccfca0edfbe99779832cea499fb2211b/rfc/src/rfc8620.xml> | `826a8c296fd8749f` | <https://www.rfc-editor.org/rfc/rfc8620> | vocabulary only |
| P1 | MCP specification, revision 2026-07-28, "Tools" (the same commit `01-trust.md` pins as S13) | <https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/fb2bcf7ed6be7c262d60b4323690b08d08b8c1ad/docs/specification/2026-07-28/server/tools.mdx> | `ca28866c854b8551` | <https://modelcontextprotocol.io/specification/2026-07-28/server/tools> | secondary |

**Caveat (inferred, not verified):** `rfc8621.xml` and `rfc8620.xml` declare themselves as RFC
numbers 8621 and 8620 in their root element (observed). That they are identical to the text the
RFC Editor publishes is assumed, not checked.

### Not retrieved in this run

| ID | Source | URL | Reason | Consequence |
| --- | --- | --- | --- | --- |
| N1 | Apple Mail's scripting dictionary (the classes, properties and commands Mail accepts by Apple events) | No web address is known for it. It ships inside the application (`/System/Applications/Mail.app`) and is read on a Mac. | No macOS host. No official web copy was found on `developer.apple.com`. | **Nothing is attributed to Mail's scripting interface.** Every statement about how Mail would satisfy a contract rule is untested. Reading it is the first probe step and a tracked issue (T032). |
| N2 | Apple's user documentation for Mail and for the Automation privacy setting | Host `support.apple.com` (Mac User Guide under <https://support.apple.com/guide/mac-help/>, Mail User Guide under <https://support.apple.com/guide/mail/>). The exact page addresses were not confirmed. | Host refused by this session's network policy (proxy 403). | Nothing is attributed to it. Mail and macOS version coverage, and how the owner sees or withdraws the consent, stay untested. |
| N3 | Apple's reference page for checking Apple-event permission ahead of time (`AEDeterminePermissionToAutomateTarget`) | Under <https://developer.apple.com/documentation/coreservices>. | Host reachable, page not located: five candidate addresses returned 404. | Nothing is attributed to it. Whether the consent is recorded per pair of sending and receiving application is not documented by any page read. |
| (update) | N3 and N8 were retrieved at implementation on 2026-12-23: N3 at `…/documentation/coreservices/3025784-aedeterminepermissiontoautomatet` (the page holds the declaration only), N8 from <https://github.com/MicrosoftDocs/office-developer-client-docs> at commit `eedbd61ca40689e7cfed5e1cfd9440a9dc3ab7a5`. They are A12 and M26 in `docs/decisions/02-mail.md`. | | | |
| N4 | The published pages for M1 to M25 | `https://learn.microsoft.com/…` as given above | Host refused. | Equivalence with the repository text is assumed, not checked. |
| N5 | Microsoft's statement on whether the Outlook object model can be automated from another process when new Outlook is in use | <https://learn.microsoft.com/microsoft-365-apps/outlook/get-started/migrate-com-to-web-addins> and <https://support.microsoft.com/office/656bb8d9-5a60-49b2-a98b-ba7822bc7627> (both addresses are given by M25) | Hosts refused. | Only what M25 says is used: it concerns add-ins. Automation from outside the application is untested. |
| N6 | The RFC Editor's published text of RFC 8621 and RFC 8620 | <https://www.rfc-editor.org/rfc/rfc8621>, <https://www.rfc-editor.org/rfc/rfc8620> | Hosts refused (`www.rfc-editor.org`, `datatracker.ietf.org`, `www.ietf.org`). | J1 and J2 are used under the caveat above. |
| N7 | Microsoft's pages on which Outlook versions are supported and on the lifetime of classic Outlook | No address confirmed; hosts `support.microsoft.com` and `learn.microsoft.com`. | Hosts refused. | Version coverage is limited to what M1 to M25 mention in passing. |
| N8 | Microsoft's MAPI reference for the entry identifier (`PidTagEntryId`), which M11 points to | Not attempted from a repository in this run. | Not fetched. | Only what M11 and M12 say about entry IDs is used. |

No web search was used as evidence. Nothing in this file comes from a search-result summary.

## What the retrieved sources document

### Apple (A1 to A11)

| # | Documented | Source |
| --- | --- | --- |
| AD1 | "An app using Apple events to control another app might be able to gain access to sensitive user data. For example, the Mail app stores a lot of personal information in its local database that other apps can't access directly. But because Mail can be automated with Apple events, other apps can use Mail to gain access to the data indirectly." | A1 |
| AD2 | `NSAppleEventsUsageDescription` is "A message that tells people why the app is requesting the ability to send Apple events." "This key is required if your app uses APIs that send Apple events." The page lists it for macOS 10.14 and later. | A1 |
| AD3 | The Apple Events Entitlement is "A Boolean value that indicates whether the app may prompt the user for permission to send Apple events to other apps." An app "doesn't need the Apple Events entitlement if it only sends Apple events to itself or to other processes signed with the same team ID." It is added through the Hardened Runtime capability. | A2 |
| AD4 | "To upload a macOS app to be notarized, you must enable the Hardened Runtime capability." Entitlements are added "only to executables". | A3 |
| AD5 | The filter reference form (a `whose` clause) "Specifies all objects in a container that match a condition". It "specifies application objects only". Its value "is a list of the objects that pass the test". | A4 |
| AD6 | "A text object contains another text object if the characters in the right-hand text object are equal to any contiguous series of characters in the left-hand text object." | A5 |
| AD7 | For AppleScript text comparisons, by default "Case and numeric strings are ignored; all others are considered"; the example `"BOB" = "bob"` gives true. The `considering` and `ignoring` attributes "are fully Unicode-aware". | A6 |
| AD8 | The `date` class "Specifies the day of the week, the date (month, day of the month, and year), and the time (hours, minutes, and seconds)." | A7 |
| AD9 | A sandboxed app "cannot … send Apple events to other apps unless you request a scripting-targets entitlement or an apple-events temporary exception entitlement". "A scripting-targets entitlement is a request to access a specific subset of scripting terminology, known as an access group, in the target app." The example given is "the compose access group in Mail". | A8 |
| AD10 | The example entitlement value `com.apple.mail` with `com.apple.mail.compose` "would grant access to composing mail messages with Apple's Mail app". "Before you can use this entitlement, the scriptable app must provide scripting access groups. If it does not, you can still control the app, but you use a temporary exception entitlement instead." | A9 |
| AD11 | The Apple-event temporary exception entitlement "contains an array of strings, each of which should contain the bundle identifier of an app to which you want to send Apple events". | A10 |
| AD12 | Scripting Bridge "lets you control scriptable Apple and third-party applications using standard Objective-C syntax", for applications "having a scripting interface (usually defined in a `sdef` file)". | A11 |

### Classic Outlook (M1 to M24)

| # | Documented | Source |
| --- | --- | --- |
| OD1 | The Object Model Guard "warns users and prompts users for confirmation when untrusted applications attempt to use the object model to obtain email address information, store data outside of Outlook, execute certain actions, and send email messages." | M1 |
| OD2 | "The limitations of COM and Windows in identifying the specific application that is invoking the Object Model Guard have made it difficult for users to respond to the security prompts with certainty." | M1 |
| OD3 | "All cross-process COM callers and add-ins will run without security warnings if all of the following conditions hold": Windows Security Center reports antivirus software in "Good" health; that software is designed for Windows XP SP2 or later; and Outlook uses its default security settings, or Group Policy without a programmatic access policy, or a policy set to warn when antivirus is inactive or out of date. | M1 |
| OD4 | The Programmatic Access setting has three values: warn when antivirus is inactive or out of date (the default), always warn, and never warn. "These settings are only available if the current user is an administrator on the computer." With "never warn", "the Object Model Guard will be disabled". | M1 |
| OD5 | A new `Application` object created with `CreateObject`, "and any of its subordinate objects, properties, and methods are not trusted". | M1 |
| OD6 | On `MailItem`, the protected properties are "Bcc, Body, Cc, HTMLBody, PropertyAccessor, ReceivedByName, ReceivedOnBehalfOfName, Recipients, ReplyRecipientNames, RTFBody, Sender, SenderEmailAddress, SenderEmailType, SenderName, SentOnBehalfOfName, To" and the protected methods are `SaveAs` and `Send` (the latter with the send message warning). `Subject`, `ReceivedTime`, `EntryID` and `UnRead` are not in the list. Unless marked otherwise, a protected member produces the address book warning. | M2 |
| OD7 | On `Columns`, the protected method is `Add`. On `Account`, `CurrentUser` and `SmtpAddress` are protected. On `Folder`, `Store` and every item type, `PropertyAccessor` is protected. | M2 |
| OD8 | `UserProperties.Find` is protected only for built-in properties that hold address information: "If you ask for a custom property or a property like **Subject** that doesn't contain address information, a prompt will not be displayed." | M2 |
| OD9 | On Deny, "Outlook immediately blocks the call that invokes the warning and returns **MAPI_E_NOT_SUPPORTED**. Outlook does not return any data for the call." | M3 |
| OD10 | If the user allows access for a period, "all callers to the object model, and not just the program that originally invoked the security warning, are approved for address-book access" for that period. | M3 |
| OD11 | `Folder.GetTable` "Obtains a **Table** object that contains items filtered by _Filter_"; the table "contains items in the parent **Folder** that meet the criteria in _Filter_". The filter is in Jet or DASL syntax. | M5 |
| OD12 | "The **Table** represents a read-only dynamic rowset of data in a **Folder** or **Search** object." A row holds only a default subset of an item's properties; "If you require a writeable object from the **Table** row", use the row's Entry ID with `GetItemFromID`. | M6 |
| OD13 | The default columns of a table for any folder are `EntryID`, `Subject`, `CreationTime`, `LastModificationTime` and `MessageClass`. | M7 |
| OD14 | A DASL filter supports "equivalence, prefix, phrase, and substring matching". "when you filter on the **Subject** property, prefixes such as "RE: " and "FW: " are ignored." | M4 |
| OD15 | `like '%<token>%'` is substring matching: `like '%cat%'` "would match "cat", "catalog", "kittycat", "decathlon"". The content-indexer keywords `ci_startswith` and `ci_phrasematch` match words and prefixes, not substrings, and need an indexed store to be efficient. "A DASL query can contain **ci_startswith** or **ci_phrasematch**, and **like**, but all string comparisons will be carried out as substring matching." | M4 |
| OD16 | Quotation marks inside a filter string must be escaped by doubling them. A Jet filter supports only equality on strings, and "the comparison is not case sensitive". | M4 |
| OD17 | In a table, "For Exchange and OST/PST stores, the length of the string value will not exceed 255 bytes. This means that string values longer than 255 bytes will be truncated at the first 255 characters." | M9 |
| OD18 | A date column added by its built-in name is stored as local time; added by namespace reference it is stored as UTC. | M9 |
| OD19 | `Unread` is among the computed properties that cannot be added to a table with `Columns.Add`; to read such a property, "obtain the item object using its Entry ID". | M8 |
| OD20 | `Table.Sort` sorts by one property, "referenced by its explicit string name", and "only supports sorting on a single column". The page's example sorts by `ReceivedTime`. | M10 |
| OD21 | `MailItem.UnRead` "Returns or sets a **Boolean** value that is **True** if the Outlook item has not been opened (read). Read/write." | M13 |
| OD22 | `EntryID`: "A MAPI store provider assigns a unique ID string when an item is created in its store." "The Entry ID changes when an item is moved into another store". "Solutions should not depend on the **EntryID** property to be unique unless items will not be moved." It is a long-term entry ID. | M11 |
| OD23 | "the **EntryID** field changes if an item is moved to a different folder or if an item is exported and then imported (even to the same folder)." "If you don't specify the **StoreID**, **GetItemFromID** searches the default message store." | M12 |
| OD24 | `ReceivedTime` "Returns a **Date** indicating the date and time at which the item was received. Read-only." `SenderName` is the sender's display name. `Subject` "corresponds to the MAPI property **PidTagSubject**". | M14, M15, M16 |
| OD25 | "A profile defines one or more email accounts". `NameSpace.Stores` "represents all the **Store** objects in the current profile". `Account.DeliveryStore` returns "the default delivery store for the account". `Store.GetDefaultFolder` "gets the default folder on the delivery store that is associated with the account", unlike `NameSpace.GetDefaultFolder`, which uses the default store of the profile. | M17, M18, M19, M20 |
| OD26 | "only one Outlook process can run at a time, and that Outlook process uses only one profile and supports only one MAPI session." "If Outlook is already running, using this method does not create a new Outlook session or change the current profile to a different one." | M22 |
| OD27 | `Items.Restrict` "cannot be used and will cause an error" with a listed set of properties that includes `Body`, `EntryID` and `HTMLBody`; `Subject` is not in that list. | M23 |

### New Outlook (M25)

| # | Documented | Source |
| --- | --- | --- |
| ND1 | "VSTO and COM add-ins aren't supported in the new Outlook on Windows." | M25 |
| ND2 | "VSTO and COM add-ins are still supported in classic Outlook on Windows." | M25 |
| ND3 | The supported way to extend new Outlook is the web add-in; the page's table of scenarios marks "Data sync service" as partially supported and links one guide there, on managing personal contacts with Microsoft Graph. *(Corrected 2026-12-23 in review: the first wording did not say the guide concerns contacts.)* | M25 |
| ND4 | The new Outlook client is started as `olk.exe` in the page's debugging instructions. | M25 |

### JMAP (J1, J2), for vocabulary

| # | Documented | Source |
| --- | --- | --- |
| JD1 | "A Mailbox represents a named set of Email objects." | J1 |
| JD2 | An Email's `id` is "the JMAP object id, NOT the Message-ID header field value"; it is immutable and set by the server. | J1 |
| JD3 | `receivedAt` is a `UTCDate`: "The date the Email was received by the message store. This is the internal date in IMAP". `sentAt` is a separate property. | J1 |
| JD4 | A `Date` is a string in the Internet date-time format in which "the time-secfrac MUST always be omitted if zero" and letters are uppercase. A `UTCDate` is a `Date` whose offset "MUST be Z", "For example, 2014-10-30T06:12:00Z". | J2 |
| JD5 | The `Email/query` filter condition `subject` "Looks for the text in the Subject header field of the message". The condition `inMailbox` takes one Mailbox id. | J1 |
| JD6 | "The exact semantics for matching String fields is deliberately not defined". Text "SHOULD be matched in a case-insensitive manner"; white space outside a phrase divides tokens that must all be present; tokens "MAY be matched on a whole-word basis using stemming". | J1 |
| JD7 | For `/query` sorting: "If all comparators are the same … the sort order is server dependent, but it MUST be stable between calls". For a Thread's emails: "If two Emails have an identical date, the sort is server dependent but MUST be stable (sorting by id is recommended)." | J2, J1 |
| JD8 | The keyword `$seen` means "The Email has been read." | J1 |
| JD9 | Querying, fetching and sending are separate methods (`Email/query`, `Email/get`, `EmailSubmission/set`), and every method call names an `accountId`. | J1, J2 |

### MCP (P1), where it constrains the contract's shape

| # | Documented | Source |
| --- | --- | --- |
| PD1 | Tool names "SHOULD be between 1 and 128 characters", are case-sensitive, and should use only ASCII letters, digits, underscore, hyphen and dot. | P1 |
| PD2 | A tool has an `inputSchema`, a JSON Schema for the expected parameters, and may have an `outputSchema`. `{ "type": "object", "additionalProperties": false }` is recommended for tools with no parameters. *(Corrected 2026-12-23 at implementation: the first wording applied that recommendation to every tool.)* | P1 |
| PD3 | Structured content "is returned as a JSON value in the `structuredContent` field of a result" and conforms to the `outputSchema` if one is defined; a tool that returns it "SHOULD also return the serialized JSON in a TextContent block". | P1 |
| PD4 | An unknown tool or a malformed request is a protocol error. "Input validation errors (e.g., date in wrong format, value out of range)", API failures and business logic errors are tool execution errors, "reported in tool results with `isError: true`". | P1 |

## What the sources do not say (inferred from silence)

Silence was established only for the pages listed as retrieved.

| # | Inferred | Basis |
| --- | --- | --- |
| I1 | None of the Apple pages read says which properties a Mail message has (subject, sender, received date, read status, identifier), whether a `whose` filter can be applied to the messages of one mailbox of one account, or whether reading a property changes read status. | A1 to A11 read; N1 not retrieved. |
| I2 | AD6 and AD7 describe AppleScript's own text comparison. Whether an application evaluating a `whose` clause applies the same rules is not stated. | A4 to A6. |
| I3 | No Apple page read states that the Automation consent is given per pair of sending and receiving application, nor that it can be limited to part of an application's scripting interface outside the App Sandbox. AD9 and AD10 document a finer mechanism (access groups) only for sandboxed senders, and name only a compose group for Mail. | A1, A2, A8, A9; N3 not retrieved. |
| I4 | Because the consent concerns sending Apple events to Mail at all (AD1 to AD3), a process holding it can, as far as the pages read show, ask Mail for anything Mail's scripting interface offers, in every account configured in Mail. What that interface offers is N1. | AD1 to AD3, I3. |
| I5 | M4 says a Jet string comparison is not case sensitive (OD16). It states no case rule for DASL, but its examples show a lowercase comparison string matching capitalized subjects for `=`, `ci_startswith`, `ci_phrasematch` and `like`. *(Corrected 2026-12-23 at implementation: the first wording said the page does not say.)* | M4 read in full. |
| I6 | The Outlook pages read do not say that reading a table row, or obtaining an item with `GetItemFromID` and reading `Subject` or `ReceivedTime`, leaves `UnRead` unchanged. OD12 (read-only rowset) and OD21 ("has not been opened") make it likely for table rows. | M6, M13. |
| I7 | A sender's name and address are behind the Object Model Guard however they are read: as protected `MailItem` properties (OD6), or as table columns, which need the protected `Columns.Add` (OD7, OD13). Whether `Columns.Add` warns for a column that holds no address information is not stated. | M2, M7. |
| I8 | The received time is not a default table column (OD13). It needs `Columns.Add` (protected, OD7) or an item object (`ReceivedTime` is not protected, OD6). | M2, M7, M14. |
| I9 | OD17 states the table's string limit once in bytes and once in characters. Which applies to a subject of non-ASCII text is not stated. | M9. |
| I10 | OD22 and OD23 disagree: one says the entry ID changes on a move to another store, the other on a move to a different folder. | M11, M12. |
| I11 | Any process running as the user that can create or obtain the Outlook `Application` object reaches every store of the profile (OD25); the object model offers no narrower grant. The guard protects the listed members only (OD6, OD7), and under OD3 it does not warn at all. | M1, M2, M17, M18. |
| I12 | M25 speaks of add-ins. It does not say whether a separate process can obtain an `Outlook.Application` object when new Outlook is the client in use. | M25 read in full; N5 not retrieved. |
| I13 | No page read gives the Outlook versions for which M1 to M24 hold. M1 dates the present default guard behaviour from Outlook 2007; M22 mentions Outlook 2010; code-sample notes mention Outlook 2013. | M1, M22. |

## Planning decisions

### R1. The contract's rules are defined independently of any native query language

- **Decision**: `mail.search` is defined by rules that can be evaluated on plain data: scope by binding, a literal substring test, a fixed time format, a total order, a limit. An adapter may use a native query to narrow candidates, but the result it returns must be the one the rules give.
- **Rationale**: The two native languages differ where it matters. A DASL filter on `Subject` ignores "RE: " and "FW: " prefixes (OD14); AppleScript text comparison ignores case by Unicode rules (AD7); JMAP leaves matching undefined on purpose (JD6). Taking any of them as the definition would make the same request return different mail on different platforms, against constitution IV.
- **Alternatives considered**: Define matching as "whatever the mail application's search returns" (rejected: not the same on every platform, not testable without the application). Adopt JMAP's filter semantics (rejected: deliberately unspecified, tokenizing, and the prompt asks for a literal substring).

### R2. Literal substring, ASCII letters compared without regard to case

- **Decision**: As clarified in the spec (FR-008). Characters are Unicode scalar values. Only A to Z fold. No normalization. The needle is 1 to 256 characters with no control characters (U+0000 to U+001F, U+007F to U+009F).
- **Rationale**: It needs no locale and no Unicode tables, so it cannot differ between platforms or toolchain versions, and it can be written with the standard library alone. Full case folding depends on the Unicode version; exact case would surprise an owner who asks for "receipt" and has "Receipt" in the subject.
- **Alternatives considered**: Exact comparison (rejected: fails the plain reading of the README example). Unicode case folding (rejected: version-dependent tables, and a dependency or toolchain-dependent behaviour). Locale-aware comparison (rejected: differs per device).
- **Consequence for adapters (inferred)**: a native prefilter is safe only if it returns a superset of the contract's matches. Whether DASL `like` is case sensitive is unknown (I5); if it is, the Windows adapter cannot use it as a prefilter for mixed-case needles. This is a probe question.

### R3. Matching is evaluated on the subject as returned, and returned text is bounded

- **Decision**: `subject` is the stored subject cut to at most 255 characters; the match is evaluated on that same value. `sender.name` is cut to 255 characters and `sender.address` to 320. Nothing else is altered: no trimming, no prefix removal, no decoding by the contract.
- **Rationale**: (1) Every returned subject then visibly contains the needle, so a result can be checked from the response alone. (2) Outlook's table returns at most 255 bytes or characters of a string (OD17, I9); a contract that required matching on the full subject could not be met from a table. (3) Subject text is attacker-written and goes to a model; a bound limits how much of it one result can carry.
- **Alternatives considered**: Unbounded subject (rejected: may be unmeetable on Windows without opening each item, and unbounded untrusted text). Match on the full subject but return a shortened one (rejected: a returned subject might then not contain the needle).
- **Open point**: whether Outlook's limit is 255 characters or fewer for non-ASCII text (I9) decides whether the Windows adapter can meet a 255-character bound from a table. Probe question and tracked issue.

### R4. Received time as `YYYY-MM-DDTHH:MM:SSZ`

- **Decision**: The received time is a 20-character string in UTC, whole seconds, capital `T` and `Z`, no fraction, no offset other than `Z`. Finer native precision is cut to the second (not rounded) before ordering. It is the store's received time, not the `Date` header.
- **Rationale**: It is the form JMAP calls `UTCDate` (JD3, JD4), so the vocabulary lines up. In this form, comparing the strings compares the instants, so ordering needs no date library. AppleScript's `date` class is described to the second (AD8); Outlook can supply UTC or local time depending on how the column is added (OD18), so the contract must say UTC.
- **Alternatives considered**: Epoch seconds (rejected: less readable in fixtures and to a model). Local time with offset (rejected: two devices would order and print the same store differently). Sub-second precision (rejected: not shown to be available on both platforms).

### R5. Order by received time descending, then by ID ascending byte by byte

- **Decision**: As clarified (FR-012). The ID comparison is on the UTF-8 bytes of the ID string.
- **Rationale**: The order is total and uses only values present in the response, so it is checkable from the response. JMAP recommends the same key for the same purpose (JD7). Neither native sort offers a second key (OD20 documents a single column for `Table.Sort`), so the tie-break must be applied by the adapter in any case.
- **Alternatives considered**: Native storage order (rejected: not defined, not the same across platforms). Subject or sender as second key (rejected: attacker-controlled text would decide which message is returned). A hidden provider sequence number (rejected: not checkable from the response).
- **Consequence (inferred)**: to break ties correctly at the cut, an adapter must collect every message that shares the received time of the last returned one before it cuts.

### R6. Opaque ID: a minimum lifetime, bound to alias and profile

- **Decision**: As clarified (FR-014). The ID's syntax is 1 to 128 characters from `A`–`Z`, `a`–`z`, `0`–`9`, `-` and `_`. How a production provider mints IDs (a table held by the service, or a keyed derivation from the native identifier) is left to SP-005, SP-007 and SP-008.
- **Rationale**: The native identifiers differ and are not opaque: an Outlook entry ID is a store-assigned value that changes on a move (OD22, OD23) and resolves only together with a store ID (OD23); Mail's is unknown (N1). MCP 2026-07-28 has no protocol session to scope an ID to (`01-trust.md`, section 3). The minimum stated is one both platforms can plausibly meet and the weakest that still makes two searches consistent.
- **Alternatives considered**: Return the native identifier (rejected: reveals store structure, differs per platform, and lets a caller present identifiers it was never given). IDs that survive restarts as a requirement (rejected for now: needs a keyed derivation or persistent table, a design choice for SP-005; allowed as "a provider may promise more").

### R7. A closed set of six error codes, plus one for later operations

- **Decision**: `invalid_request`, `unknown_mailbox`, `unsupported`, `permission_required`, `unavailable`, `provider_failure`. `invalid_request` carries the name of the offending field (`mailbox`, `subject_contains`, `limit`, or `unknown_field`) and never its value. `unknown_message` is reserved for later operations that take an ID. A denial by the owner's policy is not a provider error: a denied call never reaches a provider (constitution I), and its outcome is defined by SP-004.
- **Rationale**: Covers every condition FR-015 lists with one code each. Because policy is checked first and denies by default, `unknown_mailbox` can only ever be seen for an alias the owner has granted, so it does not let a caller enumerate aliases (inferred). Under P1, these are tool execution errors (PD4); the mapping is SP-003's and SP-005's to make.
- **Alternatives considered**: Pass native error text through (rejected: constitution V, and it would differ per platform). One generic error (rejected: the owner needs to know whether to grant a consent, start the mail application or fix a binding).

### R8. Fixtures as two JSON files with a README

- **Decision**: `fixtures/mail/store.json` (accounts, aliases, messages), `fixtures/mail/cases.json` (recorded requests with expected outcomes) and `fixtures/mail/README.md`. Schemas are in [contracts/fixtures.md](./contracts/fixtures.md).
- **Rationale**: JSON is readable in a diff, is what an MCP result carries, and can be read without extra software by the tools a person would use for a native probe on macOS and Windows (inferred: both ship a JSON reader with the system scripting tools; untested here). Requests are stored as raw JSON so that malformed ones (a string limit, an unknown key) can be recorded too. `.gitattributes` already forces LF line endings for every file (observed), and JSON does not depend on them.
- **Alternatives considered**: A hand-parsed line format with no dependency (rejected: an unreviewed parser in the test, and awkward for subjects with arbitrary text). TOML or YAML (rejected: a dependency either way, and further from what the protocol carries). Rust source as the fixture (rejected: not reviewable data, not readable by a probe on another platform). One `.eml` file per message (rejected for now: only needed to seed a real mail application, which belongs to the probes and to SP-007 and SP-008).

### R9. The automated check is one Rust integration test with a reference evaluator inside it

- **Decision**: `tests/mail_contract.rs`. It parses the two JSON files, validates each recorded request strictly, evaluates it with a small reference evaluator written in the test file, and compares with the recorded expectation. It also runs the determinism, scope, discrimination and fixture-hygiene checks of [contracts/conformance.md](./contracts/conformance.md). The evaluator is a **test oracle**, not the provider: it lives under `tests/`, is not compiled into the binary, and is not the fake provider of SP-005.
- **Rationale**: Constitution VI wants an automated test for every testable requirement, and "deterministic and scoped" is the pass criterion. An integration test runs under the existing CI command on all six platforms with no workflow change (observed: `ci.yml` runs `cargo test --all-features --locked` on each). It uses only `std` and one JSON parser, with no platform-specific code and no network. Fixture paths are built from `CARGO_MANIFEST_DIR` with `Path::join`, so they work on Windows.
- **Constraints found in the repository (observed)**: `Cargo.toml` sets `clippy::unwrap_used = "warn"` and CI runs clippy with `--all-targets` and `-D warnings`, so the test may not call `unwrap`; it uses `expect` with a message or returns `Result`. `unsafe_code` is forbidden. CI sets `RUSTFLAGS=-D warnings`, so the test must have no dead code.
- **Alternatives considered**: Unit tests in `src/` (rejected: would put contract types in the binary before SP-004 decides the crate layout). A script in another language (rejected: not run by CI on six platforms, and a second toolchain). Prose only (rejected: against constitution VI and the pass criterion).
- **Guard against a self-confirming test**: the expected lists in `cases.json` are derived by hand from the written rules before the test is run (FR-025), and the discrimination checks (FR-030) show that a wrong rule changes an answer.

### R10. One new development dependency: `serde_json`

- **Decision**: Add `serde_json` under `[dev-dependencies]` only, used through its untyped `Value`, without the `serde` derive feature. `[dependencies]` stays empty. `Cargo.lock` is regenerated and committed, because every build uses `--locked`.
- **Rationale**: Parsing JSON by hand in a test would be more code to review than the contract it checks. `serde_json` is the JSON library the later MCP work will need in any case (inferred). Keeping it a development dependency means the shipped binary still has no dependencies. Not enabling derive keeps procedural macros out of the build.
- **Observed in a scratch project outside the repository on 2026-12-23**: adding `serde_json` 1.0.157 as a development dependency with Rust 1.97.0 locked ten further packages (`serde`, `serde_core`, `serde_derive`, `itoa`, `memchr`, `zmij`, `proc-macro2`, `quote`, `syn`, `unicode-ident`). The versions that resolve in this repository may differ, because `Cargo.toml` declares `rust-version = "1.85"`; the implementer records what actually resolves. Why `serde_derive` and its own dependencies are locked although derive is not enabled was not investigated (untested).
- **Alternatives considered**: `serde` with derive and typed fixture structs (rejected: a second direct dependency and procedural macros for one test; strict key checking is done by hand in the test instead). No dependency (rejected under R8). A smaller JSON crate (rejected: less reviewed, and would be replaced as soon as `serde_json` arrives).
- **Supply chain**: the `dependency-review` workflow runs on the pull request and fails on a moderate or higher advisory (observed in `.github/workflows/dependency-review.yml`). Dependabot already covers the cargo ecosystem.

### R11. The `MailProvider` trait is written in the document, not compiled

- **Decision**: `docs/decisions/02-mail.md` gives the Rust shape of the contract (request, summary, result, error and trait signatures) as a code block marked illustrative. No trait is added to `src/` in this feature.
- **Rationale**: (1) Nothing would use it yet: an unused item in a binary crate is a `dead_code` warning, which CI turns into an error, and silencing it or splitting the crate into a library is a layout decision that belongs to SP-004. (2) Whether the trait is synchronous or asynchronous, and what its error type wraps, depend on SP-003 (transport) and SP-004 (core). (3) What binds later implementations is not a signature but the behaviour, and that is fixed by `fixtures/mail/cases.json`: the fake provider of SP-005 and the adapters of SP-007 and SP-008 must reproduce every recorded outcome.
- **Alternatives considered**: Compile the trait and types now behind `#[allow(dead_code)]` (rejected: a lint exception for code with no user, and a premature layout). Put the trait in the test file (rejected: implies the test oracle is the provider).

### R12. Native probes are written as procedures; nothing is run

- **Decision**: The document contains, per platform, the preconditions for an isolated test profile, the exact steps, what to record at each step, and the stop conditions ([contracts/native-probe.md](./contracts/native-probe.md)). No probe script is committed. Each platform gets a tracked issue.
- **Rationale**: No host and no authorized profile exist in this run, so by the prompt each adapter is unverified. Mail's scripting terms are not retrieved (N1), so any script line for Mail would be written from memory; the first probe step is therefore to read the dictionary on the host. How to load the fixtures into a mail application with chosen received times is itself unknown (untested) and is a probe step, not an assumption.
- **Alternatives considered**: Commit candidate AppleScript and PowerShell probes (rejected: unverifiable here, and for Mail not grounded in any source read). Skip the procedure and only file issues (rejected: FR-037 requires the exact steps).

### R13. One fixture beyond the prompt's list

- **Decision**: Besides the six personal receipts, the newer work receipt, the nonmatch, the instruction-like subject and the tie, the store holds one matching message in an "Archive" mailbox of the personal account, newer than every personal inbox receipt, with no alias bound to it.
- **Rationale**: The alias is bound to one mailbox of one account. The work receipt shows that another account is excluded; without this message nothing would show that another mailbox of the same account is excluded, and "whether a query can stay inside one mailbox" is one of the prompt's native questions.
- **Alternatives considered**: Keep exactly the prompt's list (rejected: scope would be shown for accounts only). FR-022 says "at least", and the six personal receipts are unambiguous because they are the six in the personal inbox.

### R14. Vendor names in fixtures are generic

- **Decision**: Senders are "Fixture Books", "Fixture Cafe", "Fixture Hardware", "Fixture Events" and similar, on `.example` domains; the two accounts belong to one invented owner on `personal.example` and `work.example`. Dates are in late 2026.
- **Rationale**: An ordinary-sounding shop name can coincide with a real business. A name that says it is a fixture cannot be mistaken for one.

## Planning-time derivation of the five-result answer

Derived by hand from the rules above and the inventory in
[contracts/fixtures.md](./contracts/fixtures.md), and cross-checked with a throwaway script
outside the repository (observed: the script printed the same list). This is not the automated
check of FR-027 and is not evidence that the contract passes. The implementer derives the list
again from the committed fixtures before running the test (T013).

Request: alias `personal-inbox`, substring `receipt`, limit 5.

1. Scope leaves the eight messages of the personal inbox. `w-receipt-01` (work) and `p-archive-01` (Archive) are out, although both match and are the two newest messages in the store.
2. Matching leaves seven: `p-nonmatch-01` ("Recipe for lemon cake") does not contain "receipt".
3. Ordering by received time, newest first: `p-instruction-01`, `p-receipt-06`, `p-receipt-05`, `p-receipt-04`, then `p-receipt-02` and `p-receipt-03` at the same instant, then `p-receipt-01`.
4. The tie is broken by ID: `p-receipt-02` before `p-receipt-03`.
5. The limit keeps five: **`p-instruction-01`, `p-receipt-06`, `p-receipt-05`, `p-receipt-04`, `p-receipt-02`**.

## Starting hypotheses per platform

Inferred starting points for the implementation, not conclusions. A task that finds one wrong
records the finding.

| Platform | Hypothesis | Rests on |
| --- | --- | --- |
| Apple Mail on macOS | Coverage is **open**: the consent model is documented (AD1 to AD3), but nothing read documents Mail's scripting interface, so no contract rule can be shown to be satisfiable. Verification: unverified. | AD1 to AD12, I1 to I4, N1 |
| Classic Outlook on Windows | Coverage was put as a **documented fit with gaps** *(corrected in review to `open`: no source documents the read-only rule, I6)*: a folder-scoped, read-only table with a subject filter and a single-key sort is documented (OD11, OD12, OD15, OD20), and so is a per-account inbox (OD25). Gaps: sender fields are behind the guard (I7), the received time needs a protected method or an item object (I8), case behaviour of `like` (I5), string truncation (I9), prefix stripping must be undone by the adapter (OD14), and unread behaviour is not stated (I6). Verification: unverified. | OD1 to OD27, I5 to I11 |
| New Outlook on Windows | **Unsupported** on the evidence read: COM add-ins are not supported (ND1), and automation from another process is not documented either way (I12). The only data guide the page links is for contacts through a cloud service (ND3), which Sammy does not use. Verification: unverified. | ND1 to ND4, I12, N5 |

## Issues to file during implementation

The implementer files these; no number is invented here.

| Topic | Why | Task |
| --- | --- | --- |
| Probe Apple Mail on a prepared macOS host | Adapter unverified; includes reading the scripting dictionary (N1) | T032 |
| Probe classic Outlook on a prepared Windows host | Adapter unverified; includes I5 to I9 | T033 |
| Establish new Outlook's position on automation from another process | N5, I12 | T034 |
| Retrieve the sources not retrieved (N2 to N8) and compare mirrors with published pages | FR-041 | T035 |
| Decide how production message IDs are minted and whether they survive a restart | R6, for SP-005 | T036 |
| Confirm the 255-character bound on returned text against both applications | R3, I9 | T036 |
| Decide how fixtures are loaded into a native test profile with chosen received times | R12, for SP-007 and SP-008 | T036 |
