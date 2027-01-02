# Changelog

## [2.0.0](https://github.com/cailloumajor/opcua-line-gateway/compare/v1.2.2...v2.0.0) (2027-01-02)


### ⚠ BREAKING CHANGES

* **clickhouse:** require mutual TLS for database connections

### Features

* **clickhouse:** require mutual TLS for database connections ([2c88a5a](https://github.com/cailloumajor/opcua-line-gateway/commit/2c88a5aaec568e2a600179aa769af6be489f83f4))
* **traceability:** version the ClickHouse schema and check migrations on startup ([6499b91](https://github.com/cailloumajor/opcua-line-gateway/commit/6499b919d3b2ca24564435ce1c12b8d2e3683906))


### Bug Fixes

* **config:** require at least one machine during deserialization and in the schema ([051227c](https://github.com/cailloumajor/opcua-line-gateway/commit/051227c15b92d0089ea60b03c627f793bf56d56b))
* **deps:** remove useless tick dependency ([35cbbec](https://github.com/cailloumajor/opcua-line-gateway/commit/35cbbec5b0d3c7fbac3225a8d95a02a6cb3cd7e4))
* **deps:** update dependency rust to v1.101.0 ([5accf56](https://github.com/cailloumajor/opcua-line-gateway/commit/5accf56b27a42448e68a2eba9cd9a97bc078ee28))
* **deps:** update rust crate async-opcua to 0.20.0 ([de56151](https://github.com/cailloumajor/opcua-line-gateway/commit/de56151929fe041674da97563084ff01d6f1ddd6))
* **deps:** update rust crate tick to 0.11.0 ([a020254](https://github.com/cailloumajor/opcua-line-gateway/commit/a020254f1c11bfdaae12481287198024667c37f3))

## [1.2.2](https://github.com/cailloumajor/opcua-line-gateway/compare/v1.2.1...v1.2.2) (2026-12-13)


### Bug Fixes

* **deps:** use default features of rustls ([543b0dd](https://github.com/cailloumajor/opcua-line-gateway/commit/543b0dd31d9a5ce8e8ad08605be62494b1d75584))

## [1.2.1](https://github.com/cailloumajor/opcua-line-gateway/compare/v1.2.0...v1.2.1) (2026-12-06)


### Bug Fixes

* **deps:** update dependency rust to v1.100.1 ([089bd0f](https://github.com/cailloumajor/opcua-line-gateway/commit/089bd0f52a28f96a95b9295f3ff9ecd7776ceca0))
* **deps:** update rust crate jiff to v1 ([891e99d](https://github.com/cailloumajor/opcua-line-gateway/commit/891e99d3977ff9f93b5aa7abdbd027d05a4e664a))
* **deps:** update rust crate tick to 0.10.0 ([df1ef50](https://github.com/cailloumajor/opcua-line-gateway/commit/df1ef50b7195baf54410c0c2908e3882d857a6bb))
* jiff v1 breaking changes ([0e51e4b](https://github.com/cailloumajor/opcua-line-gateway/commit/0e51e4bc77efd71199da696ae9ad451836061ff5))

## [1.2.0](https://github.com/cailloumajor/opcua-line-gateway/compare/v1.1.1...v1.2.0) (2026-11-24)


### Features

* implement reloadable mTLS for database connection ([0f13783](https://github.com/cailloumajor/opcua-line-gateway/commit/0f13783b4416b77f76b5d37013318b9e808e70b8))
* move database user configuration out of credentials ([c18b12f](https://github.com/cailloumajor/opcua-line-gateway/commit/c18b12ff80d3782099e55ae19b61dc30053fc9a2))


### Bug Fixes

* **deps:** update rust crate redb to v5 ([57311df](https://github.com/cailloumajor/opcua-line-gateway/commit/57311df387b91c803a31714dbdc6061439e0191b))
* force synchronous inserts into the database ([04e7f02](https://github.com/cailloumajor/opcua-line-gateway/commit/04e7f02d14fc77a6be0485a852de0c4c98948767))
* protect passwords from configuration ([c9987e1](https://github.com/cailloumajor/opcua-line-gateway/commit/c9987e1f9351ab10ec1de60ac0e0cc4e0a78b204))
* remove ClickHouse client features ([0625915](https://github.com/cailloumajor/opcua-line-gateway/commit/0625915661caf2597bbe7360a6b9292f97395f64))
* simplify first draining to database ([4c88df1](https://github.com/cailloumajor/opcua-line-gateway/commit/4c88df1bc626952ddad74d5d48d033315884c097))
* use Url type for database server configuration ([422f6fb](https://github.com/cailloumajor/opcua-line-gateway/commit/422f6fb98303ec177867cfdc6faa635501e75bfb))
* validate OPC-UA servers URLs at configuration parsing time ([d44e216](https://github.com/cailloumajor/opcua-line-gateway/commit/d44e216bcaf87b80083a8a84f7c79eb34ef45d86))

## [1.1.1](https://github.com/cailloumajor/opcua-line-gateway/compare/v1.1.0...v1.1.1) (2026-11-17)


### Bug Fixes

* **deps:** update dependency rust to v1.100.0 ([34ab1a6](https://github.com/cailloumajor/opcua-line-gateway/commit/34ab1a623757752800e50efe807d66fb242c077b))
* disallow more than one operation part sheet per mailbox ([d391c50](https://github.com/cailloumajor/opcua-line-gateway/commit/d391c507e0d07645b89a5e04ea8b8e685bc75029))

## [1.1.0](https://github.com/cailloumajor/opcua-line-gateway/compare/v1.0.0...v1.1.0) (2026-11-12)


### Features

* add mailbox name to the part sheet tables ([ffbe795](https://github.com/cailloumajor/opcua-line-gateway/commit/ffbe79589703f70991010f8a57431c37ec2f4a41))


### Bug Fixes

* add mailbox name logging where it is relevant ([b1aab9b](https://github.com/cailloumajor/opcua-line-gateway/commit/b1aab9b7cc1b001b574e0c781922cfd8de0c43bc))

## [1.0.0](https://github.com/cailloumajor/opcua-line-gateway/compare/v0.4.11...v1.0.0) (2026-11-10)


### ⚠ BREAKING CHANGES

* PLC programs must implement the new information model, with a machine object holding a heartbeat and mailboxes. The configuration identifies nodes by BrowseNames instead of node identifiers, a machine by its namespace URL and machine object node identifier, the line identifier is common to all machines, and the publish interval moves to the OPC-UA server configuration. Cached general part sheets are keyed by BrowseName, so existing cache files are not compatible. At each connection to a machine, a request code other than reset already set in a mailbox is refused with the 93 response code, instead of being handled unless already answered.

### Features

* allow handling multiple traceability mailboxes ([9c5aca2](https://github.com/cailloumajor/opcua-line-gateway/commit/9c5aca2d7bc87594a32045bcfed419779a38a137))


### Bug Fixes

* **deps:** update dependency jsonschema-markdown to v2026.11.0 ([eea7962](https://github.com/cailloumajor/opcua-line-gateway/commit/eea7962d3176b482f0a5f34af86fef73cb4058e3))
* **deps:** update rust crate tick to 0.9.0 ([829d676](https://github.com/cailloumajor/opcua-line-gateway/commit/829d67647a2133c0d9daaa0b9d188a980d8ce839))
* manage documentation generator dependencies with uv ([434e6e0](https://github.com/cailloumajor/opcua-line-gateway/commit/434e6e0bd2305f24bbf0e7c242590e2d1fa0bcdf))
* refuse machines without traceability mailbox ([c4c351f](https://github.com/cailloumajor/opcua-line-gateway/commit/c4c351ff95525a9717b70d759f74c8790cd779df))
* respond with an error code on invalid part ID read length ([db62c8e](https://github.com/cailloumajor/opcua-line-gateway/commit/db62c8e5fa8850d6dfeae7f10938a61da1eacfc9))

## [0.4.11](https://github.com/cailloumajor/opcua-line-gateway/compare/v0.4.10...v0.4.11) (2026-10-28)


### Features

* include example configuration files in Debian package ([e52859f](https://github.com/cailloumajor/opcua-line-gateway/commit/e52859f6f2c8f3fd05f679acd7422639ed75bf3e))
* remove handling of log file rotation and compression ([f9cc32b](https://github.com/cailloumajor/opcua-line-gateway/commit/f9cc32b9e8aa170b2ca573ab64cb9e9cc877eb05))


### Bug Fixes

* **test:** add Debian package tests ([f1746a4](https://github.com/cailloumajor/opcua-line-gateway/commit/f1746a45c41eb42501f3543de6906139b8b24e52))

## [0.4.10](https://github.com/cailloumajor/opcua-line-gateway/compare/v0.4.9...v0.4.10) (2026-10-28)


### Bug Fixes

* **deps:** update rust crate parking_lot to 0.13.0 ([89193f9](https://github.com/cailloumajor/opcua-line-gateway/commit/89193f9744ef32e9d8cf238edc7986b2b83ea0d9))
* **deps:** update rust crate tick to 0.8.0 ([9abc4ff](https://github.com/cailloumajor/opcua-line-gateway/commit/9abc4ff0af718af70392fdb9d6ff8fdd8bd3f47b))
* stop using {lock,read}_arc methods ([6ba360f](https://github.com/cailloumajor/opcua-line-gateway/commit/6ba360fa599bdf4440e0af81111b32c07f92b77d))

## [0.4.9](https://github.com/cailloumajor/opcua-line-gateway/compare/v0.4.8...v0.4.9) (2026-10-22)


### Features

* allow reading of log files by group and other ([b636508](https://github.com/cailloumajor/opcua-line-gateway/commit/b636508d1ec29b77af67877df0176ee3750b2377))

## [0.4.8](https://github.com/cailloumajor/opcua-line-gateway/compare/v0.4.7...v0.4.8) (2026-10-22)


### Features

* implement logging in rotated files in a directory ([589e568](https://github.com/cailloumajor/opcua-line-gateway/commit/589e568a375cf44ed30c53f9f7afe19bc90daf45))

## [0.4.7](https://github.com/cailloumajor/opcua-line-gateway/compare/v0.4.6...v0.4.7) (2026-10-20)


### Bug Fixes

* **deps:** update dependency rust to v1.99.1 ([15c4286](https://github.com/cailloumajor/opcua-line-gateway/commit/15c4286f80deac2f67310d9d4a6e224f18546d77))
* **deps:** update indirect dependency rustls-webpki ([c77846f](https://github.com/cailloumajor/opcua-line-gateway/commit/c77846fb0e43b918a636ccfd02a37032aa694f90))
* do not store namespace index in the cache ([bad4a2e](https://github.com/cailloumajor/opcua-line-gateway/commit/bad4a2e2c44aa69165226f082d9bbe8bf12a7169))

## [0.4.6](https://github.com/cailloumajor/opcua-line-gateway/compare/v0.4.5...v0.4.6) (2026-10-16)


### Bug Fixes

* typo in environment variable used to detect journald ([6de188e](https://github.com/cailloumajor/opcua-line-gateway/commit/6de188e13e47c4e619436df34ef97d225a6a3311))

## [0.4.5](https://github.com/cailloumajor/opcua-line-gateway/compare/v0.4.4...v0.4.5) (2026-10-16)


### Features

* allow logging to systemd-journald if applicable ([6b20c4b](https://github.com/cailloumajor/opcua-line-gateway/commit/6b20c4b65687d8f217de928e73911d97f735d532))

## [0.4.4](https://github.com/cailloumajor/opcua-line-gateway/compare/v0.4.3...v0.4.4) (2026-10-16)


### Features

* allow configuring nodes excluded from general part sheet read ([ba0d8a0](https://github.com/cailloumajor/opcua-line-gateway/commit/ba0d8a0860b0a85f5421dc83806c1bbebadf0870))
* enable configuration object serialization ([8d36c49](https://github.com/cailloumajor/opcua-line-gateway/commit/8d36c491434be15b9aa59a1e57768ea12e646db9))


### Bug Fixes

* add a more explicit error if part sheet browsing is empty ([01de638](https://github.com/cailloumajor/opcua-line-gateway/commit/01de6383c15804a1428500321784629261bb1106))
* **deps:** update dependency rust to v1.99.0 ([3b97692](https://github.com/cailloumajor/opcua-line-gateway/commit/3b97692df9dce38a221569dfe346ce98a739eb4c))
* handle initial request code unless already answered ([f1e7f65](https://github.com/cailloumajor/opcua-line-gateway/commit/f1e7f653e353b0df65f74c5fbc8c325f306fe1bd))
* implement a time provider to replace global timezone ([5a83df0](https://github.com/cailloumajor/opcua-line-gateway/commit/5a83df0a64b76c9c36560bcefe58de6e7031dcfd))
* make `init_system_timezone` idempotent ([4b1c3bb](https://github.com/cailloumajor/opcua-line-gateway/commit/4b1c3bbed5e40cb5b4343685fee3894ed2987143))
* remove remaining block_in_place usage in favor of spawn_blocking ([8e3f665](https://github.com/cailloumajor/opcua-line-gateway/commit/8e3f665f79d714c87ce607aa43bdd4a5cf58361a))
* turn a panicking error handling to recoverable ([0e436d0](https://github.com/cailloumajor/opcua-line-gateway/commit/0e436d098dc65f98cab749884541c25ea0599b99))

## [0.4.3](https://github.com/cailloumajor/opcua-line-gateway/compare/v0.4.2...v0.4.3) (2026-10-01)


### Bug Fixes

* allow to skip insertion if there is no row to insert ([3895c6f](https://github.com/cailloumajor/opcua-line-gateway/commit/3895c6fbc60099fc4e0092eb7a2ad7b34e069353))

## [0.4.2](https://github.com/cailloumajor/opcua-line-gateway/compare/v0.4.1...v0.4.2) (2026-09-30)


### Bug Fixes

* group similar error codes ([413bdaa](https://github.com/cailloumajor/opcua-line-gateway/commit/413bdaabe2097dc52cb5e366e588b24e7fa13835))

## [0.4.1](https://github.com/cailloumajor/opcua-line-gateway/compare/v0.4.0...v0.4.1) (2026-09-30)


### Bug Fixes

* adjust response error codes ([f78e244](https://github.com/cailloumajor/opcua-line-gateway/commit/f78e2441275071a345be3ffdc52b7b4bba2a8e9d))

## [0.4.0](https://github.com/cailloumajor/opcua-line-gateway/compare/v0.3.0...v0.4.0) (2026-09-30)


### ⚠ BREAKING CHANGES

* implement credentials provided by systemd or equivalent

### Features

* implement credentials provided by systemd or equivalent ([1faefb9](https://github.com/cailloumajor/opcua-line-gateway/commit/1faefb94a33bc1092dfa7bf7ba0ad5634c4f9060))

## [0.3.0](https://github.com/cailloumajor/opcua-line-gateway/compare/v0.2.0...v0.3.0) (2026-09-30)


### ⚠ BREAKING CHANGES

* use NodeIds instead of numeric identifiers at runtime

### Features

* implement operation part sheet data flow ([f06aff1](https://github.com/cailloumajor/opcua-line-gateway/commit/f06aff10cd6ac04393b052f54316c9215ab9afc0))
* use NodeIds instead of numeric identifiers at runtime ([2334517](https://github.com/cailloumajor/opcua-line-gateway/commit/2334517a5e3352db721f72e4350c68b228f4197c))

## [0.2.0](https://github.com/cailloumajor/opcua-line-gateway/compare/v0.1.3...v0.2.0) (2026-09-25)


### ⚠ BREAKING CHANGES

* rework the configuration with common traceability OPC-UA

### Features

* rework the configuration with common traceability OPC-UA ([b362e44](https://github.com/cailloumajor/opcua-line-gateway/commit/b362e4474b910a35d7c4e521c487fd811b45e012))


### Bug Fixes

* **deps:** update dependency rust to v1.98.1 ([cc5d1be](https://github.com/cailloumajor/opcua-line-gateway/commit/cc5d1bec0f485435098afb7e5ebfea68be1fe91a))
* update general part sheet table structure according to last changes ([a161195](https://github.com/cailloumajor/opcua-line-gateway/commit/a1611955a96e8b43d147dbd729697da60528bdb1))

## [0.1.3](https://github.com/cailloumajor/opcua-line-gateway/compare/v0.1.2...v0.1.3) (2026-09-09)


### Bug Fixes

* **deb:** add maintainer field to prevent apt warnings ([9158fd3](https://github.com/cailloumajor/opcua-line-gateway/commit/9158fd3288cf56c571862985332bf8c44425a21a))

## [0.1.2](https://github.com/cailloumajor/opcua-line-gateway/compare/v0.1.1...v0.1.2) (2026-09-08)


### Bug Fixes

* **deb:** add systemd service and sysusers configuration ([efbfd44](https://github.com/cailloumajor/opcua-line-gateway/commit/efbfd4416aa1f12085b0ab960100751edc0e3a90))

## [0.1.1](https://github.com/cailloumajor/opcua-line-gateway/compare/v0.1.0...v0.1.1) (2026-09-08)


### Bug Fixes

* **ci:** include configuration schema in release artifacts ([e332ce0](https://github.com/cailloumajor/opcua-line-gateway/commit/e332ce0b6fd4cef3d82c01ad37c20e531be2f834))

## 0.1.0 (2026-09-07)


### Features

* add general part sheet table configuration ([54af6ab](https://github.com/cailloumajor/opcua-line-gateway/commit/54af6abbf5c253739e32618004a062a20537349f))
* add model design generator ([05de00f](https://github.com/cailloumajor/opcua-line-gateway/commit/05de00fb0d08f50aa3750503d2024d65509799af))
* add OPC-UA user/pass validation ([b4abe46](https://github.com/cailloumajor/opcua-line-gateway/commit/b4abe46f0e47b6bad3efe352e5ca5abd7e636cee))
* add traceability database configuration options ([74abba7](https://github.com/cailloumajor/opcua-line-gateway/commit/74abba7c1bc725b1a6ac7099f969d88c4c41760c))
* add utility methods on OPC-UA server configuration ([58bf0e6](https://github.com/cailloumajor/opcua-line-gateway/commit/58bf0e69824b9dfc0d50b3be1202de923f4b8211))
* block part sheets saving requests if queues draining does not go well ([3033ab7](https://github.com/cailloumajor/opcua-line-gateway/commit/3033ab7fef96519822c2f0721d0168441f3603ad))
* implement custom conversion from DataValue to Rust types ([e0de951](https://github.com/cailloumajor/opcua-line-gateway/commit/e0de95146ab9514ca39d7399a31000025fa6b73e))
* implement general part sheet encoding and queuing ([8351ff5](https://github.com/cailloumajor/opcua-line-gateway/commit/8351ff55338de202044075b0d07e9620f405d721))
* implement general part sheet read request ([da733b4](https://github.com/cailloumajor/opcua-line-gateway/commit/da733b43154bb5352a3769438f8372b6f8814fd5))
* implement general part sheet retrieval from cache ([a119f6e](https://github.com/cailloumajor/opcua-line-gateway/commit/a119f6e4bf133b3217fcc486e564dec2100b6cf9))
* implement general part sheet saving ([5bc7c84](https://github.com/cailloumajor/opcua-line-gateway/commit/5bc7c84c26ed3f843d55362f30a466d53129b3cb))
* implement heartbeat and scaffold part ID creation ([35248cd](https://github.com/cailloumajor/opcua-line-gateway/commit/35248cd092e066c06129462165d12359513eca24))
* implement OPC-UA client creation ([2386b5e](https://github.com/cailloumajor/opcua-line-gateway/commit/2386b5e1d97090c1cbbaebfde9822c4a9b8b9e99))
* implement parsing and formatting of part reference ([bcf3e9b](https://github.com/cailloumajor/opcua-line-gateway/commit/bcf3e9b0e68c1e5c28efdfeaeed9ee1a1d01ba72))
* implement part identifier handler ([07b641c](https://github.com/cailloumajor/opcua-line-gateway/commit/07b641c2e0fb20bbecc6e4ec24c4acdf9a7da846))
* implement part sheet encoding for caching ([16b44f7](https://github.com/cailloumajor/opcua-line-gateway/commit/16b44f7cd5dd5cc188ede80bfa982e91831ce6d0))
* implement part sheets queuing and insertion in database ([97b7965](https://github.com/cailloumajor/opcua-line-gateway/commit/97b79650d8026443e6f8ebcbc7af0467961fe5c6))
* implement session and session manager ([fb7b0c9](https://github.com/cailloumajor/opcua-line-gateway/commit/fb7b0c9ef6a58a85033ab0584b34b6ad4ebb335f))
* implement session lifetime management ([1a33501](https://github.com/cailloumajor/opcua-line-gateway/commit/1a335019b4c983e6e0f77e93f7e0abe66b2d8b96))
* implement Variant serialization and add a check at initialization ([971770c](https://github.com/cailloumajor/opcua-line-gateway/commit/971770c7bdb8b2a0ec98e733dabdfc651eb0a5ac))
* include browse name in part sheet nodes ([09aaf95](https://github.com/cailloumajor/opcua-line-gateway/commit/09aaf95b56294f8a902543ededbca0fc102fffcf))
* initial implementation of traceability handler ([8321f47](https://github.com/cailloumajor/opcua-line-gateway/commit/8321f47a2cb154837a4dea7698fb8506f6e5a20a))
* move instead of borrow for data types conversion ([da77979](https://github.com/cailloumajor/opcua-line-gateway/commit/da7797982fb01d9d0926bbb63e952b5591f272d7))
* move queues threshold to a configuration option ([3d1eed8](https://github.com/cailloumajor/opcua-line-gateway/commit/3d1eed89dc165a33da1b927d19faba6741660090))
* move schema generation to a xtask subcrate ([2299569](https://github.com/cailloumajor/opcua-line-gateway/commit/2299569bd4eddc2d4561a53d5ed83a0ddf28c44b))
* scaffold application configuration ([644c43b](https://github.com/cailloumajor/opcua-line-gateway/commit/644c43b5400d2faf888a7423e135e11d985bfa44))
* scaffold error response code implementation ([c9e0745](https://github.com/cailloumajor/opcua-line-gateway/commit/c9e07454b9be3d0c77bff4a127562f1c7484d53a))
* scaffold OPC-UA server configuration ([df52317](https://github.com/cailloumajor/opcua-line-gateway/commit/df52317ff7f4d0da11de0edba8febcf48352895c))
* simplify session manager ([2fd212c](https://github.com/cailloumajor/opcua-line-gateway/commit/2fd212c0170389bedbd10215a51737d1044af1ff))
* validate at least one server is provided in the configuration ([8dd9da5](https://github.com/cailloumajor/opcua-line-gateway/commit/8dd9da5b3fd534ca859ad16860705bf501886c1f))
* validate part identifier when read from machine ([b88fb3f](https://github.com/cailloumajor/opcua-line-gateway/commit/b88fb3f1f262d12acdbe69bd684c85d615d73938))


### Bug Fixes

* add a check for first draining task run status ([a07f6c6](https://github.com/cailloumajor/opcua-line-gateway/commit/a07f6c6734d9af94a1ae903296f57311df3d6e54))
* adjust the queues threshold to a real world value ([d384897](https://github.com/cailloumajor/opcua-line-gateway/commit/d38489750e1666b31ad85f460562ea76cb2c521b))
* allow writing to multiple nodes ([2537318](https://github.com/cailloumajor/opcua-line-gateway/commit/2537318a86c2efbed26e079096741e7103f9575e))
* decouple general part sheet structure from the application ([9841a62](https://github.com/cailloumajor/opcua-line-gateway/commit/9841a62bedffccd139e52f3e8e6920da935b7b19))
* **deps:** update clickhouse crate ([b77859f](https://github.com/cailloumajor/opcua-line-gateway/commit/b77859f67324f1033a5e766b730e49a62b947415))
* **deps:** update Rust to 1.96.1 ([00b4f23](https://github.com/cailloumajor/opcua-line-gateway/commit/00b4f23068ec86f28812d120f4118afd45371b85))
* **deps:** upgrade Rust to 1.97.0 ([0ecd8dd](https://github.com/cailloumajor/opcua-line-gateway/commit/0ecd8dda7318b7b5885dc94b51521689d3be172b))
* **deps:** upgrade Rust to 1.98.0 ([3d76170](https://github.com/cailloumajor/opcua-line-gateway/commit/3d76170b1185e6f367a42aa112eb347444078b2b))
* do not stop joining traceability tasks on the first error ([a5b6881](https://github.com/cailloumajor/opcua-line-gateway/commit/a5b6881b51ec29a30c961e3bc4abaf00f6fe0d28))
* find the part identifier index in general part sheet at initialization ([51f394f](https://github.com/cailloumajor/opcua-line-gateway/commit/51f394fc80afd2818d97b72abc0b67c2c9aeb9ad))
* implement cacheable part sheet as an own type ([c25b7fb](https://github.com/cailloumajor/opcua-line-gateway/commit/c25b7fb675b59a236ec47d2101e8c377ea091b38))
* implement Clone on configuration ([e343488](https://github.com/cailloumajor/opcua-line-gateway/commit/e343488c55d0dfd02c02f28318209ac42ff05ebe))
* include node identifiers in encoded part sheet ([6f8de1b](https://github.com/cailloumajor/opcua-line-gateway/commit/6f8de1b3c640bfce3eec58ebc9167832cf2b6638))
* include part sheet encoding in the cache module ([ab43fa1](https://github.com/cailloumajor/opcua-line-gateway/commit/ab43fa188a97da29e4bf703dc95adb4d699ed03f))
* increase OPC-UA request timeout to reasonable value ([dab06e4](https://github.com/cailloumajor/opcua-line-gateway/commit/dab06e4bf806aaccd7c03fb9d08e7de0300c8fab))
* log signals handler task end ([98680ec](https://github.com/cailloumajor/opcua-line-gateway/commit/98680ecb8e4de20450910b82eef3f05bdeb69ef4))
* make read_values function generic over an iterable ([0745f65](https://github.com/cailloumajor/opcua-line-gateway/commit/0745f65ae2945b3f4b299b70f41268d335c70119))
* move part identifier node ID configuration to common traceability settings ([a29a002](https://github.com/cailloumajor/opcua-line-gateway/commit/a29a00225fd4979c36f568610675ce21839a9945))
* move traceability handler in its own module ([0b0b5b2](https://github.com/cailloumajor/opcua-line-gateway/commit/0b0b5b2666116eea5c42ea506bf25594123e5788))
* remove unneeded browsed nodes sorting ([9817e25](https://github.com/cailloumajor/opcua-line-gateway/commit/9817e25c7d27d2b13fa2bda24eaa5de99009d98c))
* remove unneeded Cursor ([d1dd549](https://github.com/cailloumajor/opcua-line-gateway/commit/d1dd54920e413c93ce818659c0e8db75661b3062))
* remove wrongly used buffer from cache ([04e71eb](https://github.com/cailloumajor/opcua-line-gateway/commit/04e71ebf7d8f6775973e98db6744ab638a74b45b))
* reorganize the configuration ([15bb55c](https://github.com/cailloumajor/opcua-line-gateway/commit/15bb55c116c98ece9defebd3abd3e362511390df))
* restrict ASCII elements to digits or uppercase ([ba5996d](https://github.com/cailloumajor/opcua-line-gateway/commit/ba5996d99ca61d544cd2980642fedcb2e22f3b0a))
* rewrite DataValue and Variant conversion module ([b26a484](https://github.com/cailloumajor/opcua-line-gateway/commit/b26a484fb6a71c7b22e410a42e048e7249f85848))
* specify OPC-UA request and publish timeouts ([796c75c](https://github.com/cailloumajor/opcua-line-gateway/commit/796c75c2d85a1468e933a2cc85680de399d7cf02))
* start draining task early ([2720f44](https://github.com/cailloumajor/opcua-line-gateway/commit/2720f445340b599aba62212f4092a83541a04916))
* switch back to encoding functions for cache ([7f8fe71](https://github.com/cailloumajor/opcua-line-gateway/commit/7f8fe71edd471529640cb7edc5fa9fe160608103))
* switch back to spawn_blocking and u16 size for cache ([a809b76](https://github.com/cailloumajor/opcua-line-gateway/commit/a809b76168eccaad7dd038b70b841a7f70abb73a))
* use block_in_place instead of spawn_blocking ([c4e2ca4](https://github.com/cailloumajor/opcua-line-gateway/commit/c4e2ca42ac5e37c8dcf20f7c605a5375aedb8b10))


### Miscellaneous Chores

* **ci:** configure version bump as idiomatic Rust ([f0168f9](https://github.com/cailloumajor/opcua-line-gateway/commit/f0168f9d5d6fbdbd7f79a5320d2abefdc56231a3))
