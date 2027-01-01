# Changelog

## [0.6.0](https://github.com/get2knowio/sammy/compare/v0.5.0...v0.6.0) (2027-01-01)


### Features

* **approvals:** close a waiting approval when its caller is gone; time limit inside the Apple Mail script (spec 011) ([#108](https://github.com/get2knowio/sammy/issues/108)) ([2aa2c09](https://github.com/get2knowio/sammy/commit/2aa2c09fd3a169c8e697e1e21d216065cf1b43c3))
* **core:** add an owner scope that limits every agent request to marked mail ([#131](https://github.com/get2knowio/sammy/issues/131)) ([3de10b0](https://github.com/get2knowio/sammy/commit/3de10b087104cfe51aa31336c3814226285aa739))
* **http:** add sammy-http, the HTTP access point for agents on the owner's machines (spec 012, part 2) ([#128](https://github.com/get2knowio/sammy/issues/128)) ([ffde8ab](https://github.com/get2knowio/sammy/commit/ffde8ab0eb36e6e09b6a3e8d604f55bb39690dc9))
* **http:** add the remote rule set, client tokens and the remote endpoint (spec 012, part 1) ([#123](https://github.com/get2knowio/sammy/issues/123)) ([09b52c7](https://github.com/get2knowio/sammy/commit/09b52c75603e9bd04297bef31c8b3761468c68ad))
* **http:** let a client token expire, and show when each was last used ([#129](https://github.com/get2knowio/sammy/issues/129)) ([b48ce70](https://github.com/get2knowio/sammy/commit/b48ce7093839ada88bee57f6d0365b84883ed35a))

## [0.5.0](https://github.com/get2knowio/sammy/compare/v0.4.0...v0.5.0) (2026-12-27)


### Features

* **outlook:** add read-only classic Outlook mail search (spec 008) ([#87](https://github.com/get2knowio/sammy/issues/87)) ([ef43d21](https://github.com/get2knowio/sammy/commit/ef43d21baaaae1291b98bf05aacb66852129f3d3))
* **remote:** add an opt-in paired remote device prototype (spec 009) ([#98](https://github.com/get2knowio/sammy/issues/98)) ([e348bcf](https://github.com/get2knowio/sammy/commit/e348bcf5ce4c78368e5fb97da255ec06a2125a1e))

## [0.4.0](https://github.com/get2knowio/sammy/compare/v0.3.0...v0.4.0) (2026-12-26)


### Features

* **verification:** add the release-claims suite and readiness record (spec 010) ([#76](https://github.com/get2knowio/sammy/issues/76)) ([c4ec86e](https://github.com/get2knowio/sammy/commit/c4ec86e7bede0ff06e1c752dc433cb252d5345e1))

## [0.3.0](https://github.com/get2knowio/sammy/compare/v0.2.0...v0.3.0) (2026-12-24)


### Features

* **mail:** add an Apple Mail search provider, native support unverified (spec 007) ([#73](https://github.com/get2knowio/sammy/issues/73)) ([55dbf72](https://github.com/get2knowio/sammy/commit/55dbf726c44b43294a7879eec9081f79267099eb))

## [0.2.0](https://github.com/get2knowio/sammy/compare/v0.1.0...v0.2.0) (2026-12-24)


### Features

* **approvals:** add owner approvals, revocation and an audit log (spec 006) ([#64](https://github.com/get2knowio/sammy/issues/64)) ([fb06cd4](https://github.com/get2knowio/sammy/commit/fb06cd4f1aa7fbb997b147e41570e7a70535660a))
* **mail:** define and check the mail.search contract (spec 002) ([#22](https://github.com/get2knowio/sammy/issues/22)) ([7332bdd](https://github.com/get2knowio/sammy/commit/7332bdd924f76fb60ee97df78fe73a6d2d832fb6))
* **mcp:** prototype MCP interoperability over stdio (spec 003) ([#37](https://github.com/get2knowio/sammy/issues/37)) ([744ab66](https://github.com/get2knowio/sammy/commit/744ab66bcee2e5b0daf44fbaf62e8d1b520405a5))
* **mcp:** serve the first local mail.search over MCP (spec 005) ([#54](https://github.com/get2knowio/sammy/issues/54)) ([6baf976](https://github.com/get2knowio/sammy/commit/6baf9767fe4237a69717fd0b433cb0bff9968803))
* **policy:** add the policy engine core (spec 004) ([#45](https://github.com/get2knowio/sammy/issues/45)) ([d812692](https://github.com/get2knowio/sammy/commit/d812692b3d073f6c163b1ae0c185132e77019043))

## Changelog

All notable changes to Sammy are recorded here. This file is written by
[release-please](https://github.com/googleapis/release-please) from the
Conventional Commit titles of merged pull requests; do not edit it by hand.
The project uses [Semantic Versioning](https://semver.org/).
