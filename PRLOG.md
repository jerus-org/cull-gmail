# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/)
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.13] - 2026-12-22

### Changed

- chore-make the security audit pass(pr [#253])
- refactor-use jiff not chrono in cull-gmail(pr [#252])
- chore: audit baseline, toolkit 8.1.1, drop WARP.md
  (pr [#255])
- docs: add CLAUDE.md with agent rules
  (pr [#256])
- chore: add verify-signatures policy
  (pr [#257])
- chore-turn on the verify-signatures hard stop(pr [#258])

### Fixed

- deps: update rust crate clap to 4.6.10(pr [#246])
- deps: update rust crate env_logger to 0.11.12(pr [#247])
- deps: update rust crate flate2 to 1.1.11(pr [#248])
- deps: update rust crate log to 0.4.35(pr [#249])
- deps: update rust crate toml to 1.2.3(pr [#251])

## [0.1.12] - 2026-10-25

### Changed

- Support for Binary Release(pr [#245])

### Fixed

- deps: update rust crate toml to 1.1.4(pr [#223])
- deps: update rust crate log to 0.4.34(pr [#221])
- deps: update rust crate thiserror to 2.0.20(pr [#222])
- deps: update dependency toolkit to v7(pr [#224])
- deps: lock file maintenance(pr [#225])
- deps: lock file maintenance(pr [#234])
- deps: update rust crate clap to 4.6.7(pr [#226])
- deps: update rust crate config to 0.15.26(pr [#227])
- deps: update rust crate flate2 to 1.1.10(pr [#228])
- deps: update rust crate hyper-rustls to 0.27.10(pr [#229])
- deps: update rust crate thiserror to 2.0.21(pr [#230])
- deps: update rust crate toml to 1.1.6(pr [#231])
- deps: update dependency toolkit to v8(pr [#233])
- deps: lock file maintenance(pr [#235])
- deps: lock file maintenance(pr [#244])
- deps: update rust crate httpmock to 0.9.0(pr [#243])
- deps: update dependency toolkit to v8.0.3(pr [#237])
- deps: update rust crate config to 0.15.27(pr [#238])
- deps: update rust crate lazy-regex to 3.6.2(pr [#239])
- deps: update rust crate serde_json to 1.0.154(pr [#240])
- deps: update tokio packages(pr [#241])
- deps: update rust crate toml to 1.1.8(pr [#242])

## [0.1.11] - 2026-08-25

### Fixed

- deps: lock file maintenance(pr [#216])
- deps: update rust crate base64 to 0.23.1(pr [#217])
- deps: update rust crate clap to 4.6.6(pr [#218])
- deps: update rust crate futures to 0.3.34(pr [#219])
- deps: update rust crate lazy-regex to 3.6.1(pr [#220])

## [0.1.10] - 2026-07-24

### Changed

- chore-remove redundant toolkit/label job(pr [#215])

### Fixed

- deps: update dependency toolkit to v6.6.2(pr [#212])
- deps: lock file maintenance(pr [#205])
- deps: update rust crate clap to 4.6.4(pr [#206])
- deps: update rust crate futures to 0.3.33(pr [#207])
- deps: update rust crate indicatif to 0.18.6(pr [#208])
- deps: update rust crate thiserror to 2.0.19(pr [#209])
- deps: update rust crate toml to 1.1.3(pr [#210])
- deps: update serde packages(pr [#211])
- deps: update rust crate base64 to 0.23.0(pr [#213])
- deps: update rust crate tokio to 1.53.1(pr [#214])

## [0.1.9] - 2026-06-30

### Changed

- ci-run sonarcloud security on main(pr [#192])

### Fixed

- deps: update dependency toolkit to v6.2.0(pr [#189])
- deps: update rust crate assert_cmd to 2.2.1(pr [#185])
- deps: update rust crate clap to 4.6.1(pr [#186])
- deps: update rust crate hyper-rustls to 0.27.9(pr [#187])
- deps: update rust crate toml to 1.1.2(pr [#188])
- deps: update rust crate tokio to 1.52.1(pr [#190])
- deps: update dependency toolkit to v6.4.2(pr [#193])
- deps: update dependency toolkit to v6.5.0(pr [#204])
- deps: update rust crate assert_cmd to 2.2.2(pr [#194])
- deps: update rust crate assert_fs to 1.1.4(pr [#195])
- deps: update rust crate chrono to 0.4.45(pr [#196])
- deps: update rust crate config to 0.15.25(pr [#197])
- deps: update rust crate log to 0.4.33(pr [#198])
- deps: update rust crate serde_json to 1.0.150(pr [#199])
- deps: update rust crate tokio to 1.52.3(pr [#200])
- deps: update rust crate env_logger to 0.11.11(pr [#202])
- deps: update rust crate indicatif to 0.18.5(pr [#203])

## [0.1.8] - 2026-03-28

### Changed

- chore-migrate CI to circleci-toolkit 6.0.0(pr [#183])

### Fixed

- remove jq from tools verification(pr [#184])
- deps: update rust crate config to 0.15.22(pr [#179])
- deps: update rust crate env_logger to 0.11.10(pr [#180])
- deps: update rust crate toml to 1.1.0(pr [#181])

## [0.1.7] - 2026-03-14

### Fixed

- allow same label in trash and delete rules in validate(pr [#178])

## [0.1.6] - 2026-03-13

### Added

- add rules validate subcommand(pr [#177])

## [0.1.5] - 2026-03-13

### Changed

- chore-migrate to workspace structure and 3-file CI pipeline(pr [#170])

### Fixed

- deps: update rust crate config to 0.15.21(pr [#171])
- deps: update rust crate chrono to 0.4.44(pr [#165])
- deps: update rust crate clap to 4.6.0(pr [#166])
- deps: update rust crate futures to 0.3.32(pr [#167])
- deps: update rust crate indicatif to 0.18.4(pr [#168])
- deps: update rust crate toml to 1.0.6(pr [#169])
- deps: update rust crate assert_cmd to 2.2.0(pr [#172])
- deps: update rust crate tempfile to 3.27.0(pr [#173])
- deps: update rust crate tokio to 1.50.0(pr [#174])
- write README to crate dir for cargo package(pr [#175])
- add crate-level README and fix release-hook path(pr [#176])

## [0.1.4] - 2026-02-14

### Changed

- 👷 ci(circleci)-update release workflow configuration(pr [#163])

## [0.1.3] - 2026-02-14

### Changed

- 👷 ci(circleci)-fix release tag format in CircleCI config(pr [#161])
- 👷 ci(circleci)-use toolkit to update prlog(pr [#162])

## [0.1.2] - 2026-02-14

### Changed

- 🔧 chore(ci)-add version argument to pcu command(pr [#160])

## [0.1.1] - 2026-02-13

### Changed

- 👷 ci(circleci)-fix order of version command arguments(pr [#159])

## [0.1.0] - 2026-02-13

### Added

- ✨ add optional rules path argument to cli(pr [#110])
- ✨ enhance rules configuration(pr [#112])
- BREAKING: migrate to circleci-toolkit v4.2.1(pr [#134])
- add security improvements to CI(pr [#142])

### Changed

- ♻️ refactor(cli)-rename rule management subcommands for clarity(pr [#113])
- 🔧 chore(dependencies)-clap test and tidy ups(pr [#114])
- ci-enable update_pcu in label job to test fix(pr [#135])
- 👷 ci(circleci)-add release configuration for automated deployment(pr [#154])
- 👷 ci(circleci)-update release workflow configuration(pr [#155])
- 👷 ci(circleci)-simplify nextsv version calculation(pr [#156])
- 👷 ci(circleci)-add kdeets installation step to release workflow(pr [#157])
- 👷 ci(circleci)-enhance tag generation logic(pr [#158])

### Fixed

- 🐛 client: fix config root parsing(pr [#111])
- deps: update rust crate assert_fs to 1.1.3(pr [#115])
- deps: update rust crate base64 to 0.22.1(pr [#116])
- deps: update rust crate clap to 4.5.53(pr [#117])
- deps: update rust crate config to 0.15.19(pr [#118])
- deps: update rust crate flate2 to 1.1.5(pr [#119])
- deps: update rust crate futures to 0.3.31(pr [#120])
- deps: update rust crate httpmock to 0.8.2(pr [#121])
- deps: update rust crate lazy-regex to 3.4.2(pr [#122])
- deps: update rust crate predicates to 3.1.3(pr [#123])
- deps: update rust crate temp-env to 0.3.6(pr [#124])
- deps: update rust crate log to 0.4.29(pr [#125])
- deps: update rust crate serde_json to 1.0.149(pr [#126])
- deps: update rust crate assert_cmd to 2.1.2(pr [#129])
- deps: update rust crate toml to 0.9.11(pr [#127])
- deps: update rust crate dialoguer to 0.12.0(pr [#130])
- deps: update rust crate tempfile to 3.24.0(pr [#131])
- deps: update tokio packages(pr [#132])
- deps: update rust crate chrono to 0.4.43(pr [#136])
- deps: update rust crate clap to 4.5.54(pr [#137])
- deps: update rust crate flate2 to 1.1.8(pr [#138])
- deps: update rust crate hyper-rustls to 0.27.7(pr [#139])
- deps: update rust crate lazy-regex to 3.5.1(pr [#140])
- deps: update rust crate thiserror to 2.0.18(pr [#141])
- deps: resolve rustls crypto provider conflict(pr [#143])
- deps: update rust crate flate2 to 1.1.9(pr [#146])
- deps: update rust crate env_logger to 0.11.9(pr [#145])
- deps: update rust crate clap to 4.5.58(pr [#144])
- deps: update rust crate httpmock to 0.8.3(pr [#147])
- deps: update rust crate predicates to 3.1.4(pr [#148])
- deps: update rust crate toml to 0.9.12(pr [#149])
- deps: update dependency toolkit to v4.4.2(pr [#150])
- deps: update rust crate lazy-regex to 3.6.0(pr [#151])
- deps: update rust crate tempfile to 3.25.0(pr [#152])
- deps: update rust crate toml to v1(pr [#153])

## [0.0.16] - 2025-10-30

### Added

- ✨ add initialise_message_list to processor(pr [#101])
- ✨ implement batch operations for message deletion and trashing(pr [#106])
- ✨ support multiple actions per label(pr [#107])

### Changed

- ♻️ refactor(core)-rename initialise_message_list to initialise_lists(pr [#102])

### Fixed

- 🐛 gmail: handle batch delete errors(pr [#103])
- 🐛 rules: correct grammar and improve date calculation(pr [#104])
- 🐛 gmail: use GMAIL_DELETE_SCOPE for batch delete(pr [#105])
- 🐛 cli: correct rule execution order for trash and delete(pr [#108])
- 🐛 rule_processor: enhance logging for chunk processing(pr [#109])

## [0.0.15] - 2025-10-26

### Changed

- ♻️ refactor(message_list)-allow pre/post text in log_messages(pr [#100])

## [0.0.14] - 2025-10-23

### Added

- ✨ load application secret with logging(pr [#95])
- ✨ add token and auth uri config options(pr [#98])

### Changed

- ✨ init-add --skip-rules to suppress rules.toml creation for ephemeral environments(pr [#97])

### Fixed

- 🐛 config: improve config logging format(pr [#96])
- 🐛 config: reduce log verbosity(pr [#99])

## [0.0.13] - 2025-10-22

### Fixed

- 🐛 cli: load config file as optional(pr [#94])

## [0.0.12] - 2025-10-22

### Added

- 🔐 Add token export/import for ephemeral environments(pr [#87])
- ✨ guided setup to create config, rules, and OAuth2 tokens(pr [#90])

### Changed

- 📘 Add WARP.md developer guidance file(pr [#89])
- ✨ Add configurable rules directory support(pr [#91])
- 📦 build(ci)-upgrade circleci-toolkit orb to v2.13.5(pr [#93])

### Fixed

- 🐛 ci: correct default test runner value(pr [#92])

## [0.0.11] - 2025-10-20

### Added

- ✨ enhance retention policy configuration(pr [#77])
- improve documentation, tests, error handling, and formatting(pr [#78])
- ✨ improve docs, tests, idioms, and CI enforcement(pr [#79])
- ✨ introduce nextest test runner(pr [#82])

### Changed

- 📝 docs(readme)-improve library and CLI documentation(pr [#76])
- 🧰 chore(message-list)-ensure rustdoc compliance and test coverage(pr [#80])
- 📝 docs(gmail_client)-add comprehensive documentation and unit testing(pr [#81])
- 📝 docs(eol_action)-add comprehensive documentation and unit testing with safety enhancements(pr [#83])
- ♻️ refactor-remove redundant credential module(pr [#84])
- 📝 refactor(client_config)-enhance module with comprehensive docs and testing(pr [#85])
- 📚 docs(cli)-comprehensive documentation and formatting for CLI modules(pr [#86])

## [0.0.10] - 2025-10-16

### Added

- ✨ add config file support(pr [#72])
- ✨ introduce client configuration(pr [#73])
- ✨ implement config builder pattern for ClientConfig(pr [#74])
- ✨ add default subcommand for rule execution(pr [#75])

### Changed

- ♻️ refactor(rule_processor)-remove unused delete functions(pr [#66])
- ♻️ refactor(message_list)-rename messages_list to list_messages(pr [#67])
- ♻️ refactor(cli)-restructure cli commands for better organization(pr [#68])
- ♻️ refactor-rename Config to Rules(pr [#69])
- ♻️ refactor(cli)-remove config from run args(pr [#70])
- ♻️ refactor(rules)-remove credentials config(pr [#71])

### Fixed

- 🐛 rule_processor: update Gmail API scope(pr [#65])

## [0.0.9] - 2025-10-14

### Added

- ✨ add configuration options for message listing(pr [#64])

## [0.0.8] - 2025-10-14

### Changed

- ♻️ refactor(gmail)-rename labels.rs to gmail_client.rs(pr [#63])

## [0.0.7] - 2025-10-12

### Added

- ✨ add run cli command(pr [#59])
- ✨ increase default max results(pr [#60])
- ✨ add execute flag to run action(pr [#62])

### Fixed

- 🐛 utils: correct string elision boundary calculation(pr [#61])

## [0.0.6] - 2025-10-09

### Added

- ✨ implement commands dispatching(pr [#49])
- ✨ add label functionality to rules(pr [#51])
- ✨ add remove label from rule(pr [#52])
- ✨ implement action subcommand(pr [#54])
- ✨ implement batch delete functionality(pr [#57])

### Changed

- ♻️ refactor(cli)-consolidate rules and labels under config subcommand(pr [#48])
- ♻️ refactor(cli)-rename command to sub_command for clarity(pr [#55])
- ♻️ refactor(project)-move main.rs to cli directory(pr [#56])

### Fixed

- 🐛 label_cli: display labels by rule id(pr [#50])
- 🐛 config: correct grammar in EolRule display(pr [#53])

## [0.0.5] - 2025-10-08

### Added

- ✨ feat(cli): add config subcommand for end-of-life rules(pr [#34])
- ✨ implement configuration file handling(pr [#36])
- ✨ add function to list rules(pr [#39])
- ✨ implement add command(pr [#40])
- ✨ enhance rule management with BTreeMap(pr [#41])
- ✨ add support for labels to retention rules(pr [#42])
- ✨ add delete flag for retention rules(pr [#43])
- ✨ add remove command to rules cli(pr [#44])
- ✨ implement trace logging for configuration(pr [#46])

### Changed

- 📝 docs(PRLOG)-update PRLOG.md(pr [#33])
- 📝 docs(PRLOG)-update PRLOG with unreleased changes(pr [#35])

### Fixed

- 🐛 ui: correct grammar errors in eol command and trash messages(pr [#37])
- 🐛 error: refine error message for rule selector(pr [#45])
- 🐛 error: improve error message for missing labels(pr [#47])

## [0.0.4] - 2025-10-07

### Added

- ✨ add message_ids to MessageList struct(pr [#28])
- ✨ implement trash functionality(pr [#29])
- ✨ create message summary struct(pr [#30])

### Changed

- ♻️ refactor(message)-improve subject logging with early returns(pr [#25])
- ♻️ refactor(labels)-improve label listing and mapping(pr [#26])
- ♻️ refactor(message)-rename message to message_list(pr [#27])

## [0.0.3] - 2025-10-04

### Added

- ✨ add query support to list messages(pr [#22])
- ✨ add label listing subcommand(pr [#23])

### Changed

- ♻️ refactor(labels)-simplify labels struct initialization(pr [#21])
- ♻️ refactor(cli)-rename list subcommand to message(pr [#24])

## [0.0.2] - 2025-10-03

### Added

- ✨ add command line interface with logging(pr [#12])
- ✨ add list subcommand(pr [#13])
- ✨ implement list api to retrieve gmail messages(pr [#14])
- ✨ implement list functionality for Gmail API(pr [#15])
- ✨ add max results option to list command(pr [#18])
- ✨ add pagination to list command(pr [#19])
- ✨ add label filtering to list command(pr [#20])

### Changed

- 🔧 chore(release)-update PRLOG replacements for release process(pr [#9])
- 🔧 chore(ci)-remove hardcoded version from CircleCI config(pr [#10])
- 🔧 chore(config)-update Cargo.toml with lints and library settings(pr [#11])
- Delete-client(pr [#17])

### Fixed

- 🐛 list: remove debug print statement(pr [#16])

## [0.0.1] - 2025-09-30

### Changed

- ✨ feat(lib)-add addition function with test(pr [#2])
- 👷 ci(config)-add version parameter to save_next_version job(pr [#4])
- 👷 ci(circleci)-fix version string format in config(pr [#5])
- 👷 ci(circleci)-add condition to version retrieval step(pr [#6])
- 🔧 chore(config)-comment out unused pre-release replacements(pr [#7])
- 📝 docs(CHANGELOG)-add initial changelog file(pr [#8])

[#2]: https://github.com/jerus-org/cull-gmail/pull/2
[#4]: https://github.com/jerus-org/cull-gmail/pull/4
[#5]: https://github.com/jerus-org/cull-gmail/pull/5
[#6]: https://github.com/jerus-org/cull-gmail/pull/6
[#7]: https://github.com/jerus-org/cull-gmail/pull/7
[#8]: https://github.com/jerus-org/cull-gmail/pull/8
[#9]: https://github.com/jerus-org/cull-gmail/pull/9
[#10]: https://github.com/jerus-org/cull-gmail/pull/10
[#11]: https://github.com/jerus-org/cull-gmail/pull/11
[#12]: https://github.com/jerus-org/cull-gmail/pull/12
[#13]: https://github.com/jerus-org/cull-gmail/pull/13
[#14]: https://github.com/jerus-org/cull-gmail/pull/14
[#15]: https://github.com/jerus-org/cull-gmail/pull/15
[#16]: https://github.com/jerus-org/cull-gmail/pull/16
[#17]: https://github.com/jerus-org/cull-gmail/pull/17
[#18]: https://github.com/jerus-org/cull-gmail/pull/18
[#19]: https://github.com/jerus-org/cull-gmail/pull/19
[#20]: https://github.com/jerus-org/cull-gmail/pull/20
[#21]: https://github.com/jerus-org/cull-gmail/pull/21
[#22]: https://github.com/jerus-org/cull-gmail/pull/22
[#23]: https://github.com/jerus-org/cull-gmail/pull/23
[#24]: https://github.com/jerus-org/cull-gmail/pull/24
[#25]: https://github.com/jerus-org/cull-gmail/pull/25
[#26]: https://github.com/jerus-org/cull-gmail/pull/26
[#27]: https://github.com/jerus-org/cull-gmail/pull/27
[#28]: https://github.com/jerus-org/cull-gmail/pull/28
[#29]: https://github.com/jerus-org/cull-gmail/pull/29
[#30]: https://github.com/jerus-org/cull-gmail/pull/30
[#34]: https://github.com/jerus-org/cull-gmail/pull/34
[#35]: https://github.com/jerus-org/cull-gmail/pull/35
[#36]: https://github.com/jerus-org/cull-gmail/pull/36
[#37]: https://github.com/jerus-org/cull-gmail/pull/37
[#39]: https://github.com/jerus-org/cull-gmail/pull/39
[#40]: https://github.com/jerus-org/cull-gmail/pull/40
[#41]: https://github.com/jerus-org/cull-gmail/pull/41
[#42]: https://github.com/jerus-org/cull-gmail/pull/42
[#43]: https://github.com/jerus-org/cull-gmail/pull/43
[#44]: https://github.com/jerus-org/cull-gmail/pull/44
[#45]: https://github.com/jerus-org/cull-gmail/pull/45
[#46]: https://github.com/jerus-org/cull-gmail/pull/46
[#47]: https://github.com/jerus-org/cull-gmail/pull/47
[#48]: https://github.com/jerus-org/cull-gmail/pull/48
[#49]: https://github.com/jerus-org/cull-gmail/pull/49
[#50]: https://github.com/jerus-org/cull-gmail/pull/50
[#51]: https://github.com/jerus-org/cull-gmail/pull/51
[#52]: https://github.com/jerus-org/cull-gmail/pull/52
[#53]: https://github.com/jerus-org/cull-gmail/pull/53
[#54]: https://github.com/jerus-org/cull-gmail/pull/54
[#55]: https://github.com/jerus-org/cull-gmail/pull/55
[#56]: https://github.com/jerus-org/cull-gmail/pull/56
[#57]: https://github.com/jerus-org/cull-gmail/pull/57
[#59]: https://github.com/jerus-org/cull-gmail/pull/59
[#60]: https://github.com/jerus-org/cull-gmail/pull/60
[#61]: https://github.com/jerus-org/cull-gmail/pull/61
[#62]: https://github.com/jerus-org/cull-gmail/pull/62
[#63]: https://github.com/jerus-org/cull-gmail/pull/63
[#64]: https://github.com/jerus-org/cull-gmail/pull/64
[#65]: https://github.com/jerus-org/cull-gmail/pull/65
[#66]: https://github.com/jerus-org/cull-gmail/pull/66
[#67]: https://github.com/jerus-org/cull-gmail/pull/67
[#68]: https://github.com/jerus-org/cull-gmail/pull/68
[#69]: https://github.com/jerus-org/cull-gmail/pull/69
[#70]: https://github.com/jerus-org/cull-gmail/pull/70
[#71]: https://github.com/jerus-org/cull-gmail/pull/71
[#72]: https://github.com/jerus-org/cull-gmail/pull/72
[#73]: https://github.com/jerus-org/cull-gmail/pull/73
[#74]: https://github.com/jerus-org/cull-gmail/pull/74
[#75]: https://github.com/jerus-org/cull-gmail/pull/75
[#76]: https://github.com/jerus-org/cull-gmail/pull/76
[#77]: https://github.com/jerus-org/cull-gmail/pull/77
[#78]: https://github.com/jerus-org/cull-gmail/pull/78
[#79]: https://github.com/jerus-org/cull-gmail/pull/79
[#80]: https://github.com/jerus-org/cull-gmail/pull/80
[#81]: https://github.com/jerus-org/cull-gmail/pull/81
[#82]: https://github.com/jerus-org/cull-gmail/pull/82
[#83]: https://github.com/jerus-org/cull-gmail/pull/83
[#84]: https://github.com/jerus-org/cull-gmail/pull/84
[#85]: https://github.com/jerus-org/cull-gmail/pull/85
[#86]: https://github.com/jerus-org/cull-gmail/pull/86
[#87]: https://github.com/jerus-org/cull-gmail/pull/87
[#89]: https://github.com/jerus-org/cull-gmail/pull/89
[#90]: https://github.com/jerus-org/cull-gmail/pull/90
[#91]: https://github.com/jerus-org/cull-gmail/pull/91
[#92]: https://github.com/jerus-org/cull-gmail/pull/92
[#93]: https://github.com/jerus-org/cull-gmail/pull/93
[#94]: https://github.com/jerus-org/cull-gmail/pull/94
[#95]: https://github.com/jerus-org/cull-gmail/pull/95
[#96]: https://github.com/jerus-org/cull-gmail/pull/96
[#97]: https://github.com/jerus-org/cull-gmail/pull/97
[#98]: https://github.com/jerus-org/cull-gmail/pull/98
[#99]: https://github.com/jerus-org/cull-gmail/pull/99
[#100]: https://github.com/jerus-org/cull-gmail/pull/100
[#101]: https://github.com/jerus-org/cull-gmail/pull/101
[#102]: https://github.com/jerus-org/cull-gmail/pull/102
[#103]: https://github.com/jerus-org/cull-gmail/pull/103
[#104]: https://github.com/jerus-org/cull-gmail/pull/104
[#105]: https://github.com/jerus-org/cull-gmail/pull/105
[#106]: https://github.com/jerus-org/cull-gmail/pull/106
[#107]: https://github.com/jerus-org/cull-gmail/pull/107
[#108]: https://github.com/jerus-org/cull-gmail/pull/108
[#109]: https://github.com/jerus-org/cull-gmail/pull/109
[#110]: https://github.com/jerus-org/cull-gmail/pull/110
[#111]: https://github.com/jerus-org/cull-gmail/pull/111
[#112]: https://github.com/jerus-org/cull-gmail/pull/112
[#113]: https://github.com/jerus-org/cull-gmail/pull/113
[#114]: https://github.com/jerus-org/cull-gmail/pull/114
[#115]: https://github.com/jerus-org/cull-gmail/pull/115
[#116]: https://github.com/jerus-org/cull-gmail/pull/116
[#117]: https://github.com/jerus-org/cull-gmail/pull/117
[#118]: https://github.com/jerus-org/cull-gmail/pull/118
[#119]: https://github.com/jerus-org/cull-gmail/pull/119
[#120]: https://github.com/jerus-org/cull-gmail/pull/120
[#121]: https://github.com/jerus-org/cull-gmail/pull/121
[#122]: https://github.com/jerus-org/cull-gmail/pull/122
[#123]: https://github.com/jerus-org/cull-gmail/pull/123
[#124]: https://github.com/jerus-org/cull-gmail/pull/124
[#134]: https://github.com/jerus-org/cull-gmail/pull/134
[#125]: https://github.com/jerus-org/cull-gmail/pull/125
[#126]: https://github.com/jerus-org/cull-gmail/pull/126
[#129]: https://github.com/jerus-org/cull-gmail/pull/129
[#135]: https://github.com/jerus-org/cull-gmail/pull/135
[#127]: https://github.com/jerus-org/cull-gmail/pull/127
[#130]: https://github.com/jerus-org/cull-gmail/pull/130
[#131]: https://github.com/jerus-org/cull-gmail/pull/131
[#132]: https://github.com/jerus-org/cull-gmail/pull/132
[#136]: https://github.com/jerus-org/cull-gmail/pull/136
[#137]: https://github.com/jerus-org/cull-gmail/pull/137
[#138]: https://github.com/jerus-org/cull-gmail/pull/138
[#139]: https://github.com/jerus-org/cull-gmail/pull/139
[#140]: https://github.com/jerus-org/cull-gmail/pull/140
[#141]: https://github.com/jerus-org/cull-gmail/pull/141
[#142]: https://github.com/jerus-org/cull-gmail/pull/142
[#143]: https://github.com/jerus-org/cull-gmail/pull/143
[#146]: https://github.com/jerus-org/cull-gmail/pull/146
[#145]: https://github.com/jerus-org/cull-gmail/pull/145
[#144]: https://github.com/jerus-org/cull-gmail/pull/144
[#147]: https://github.com/jerus-org/cull-gmail/pull/147
[#148]: https://github.com/jerus-org/cull-gmail/pull/148
[#149]: https://github.com/jerus-org/cull-gmail/pull/149
[#150]: https://github.com/jerus-org/cull-gmail/pull/150
[#151]: https://github.com/jerus-org/cull-gmail/pull/151
[#152]: https://github.com/jerus-org/cull-gmail/pull/152
[#153]: https://github.com/jerus-org/cull-gmail/pull/153
[#154]: https://github.com/jerus-org/cull-gmail/pull/154
[#155]: https://github.com/jerus-org/cull-gmail/pull/155
[#156]: https://github.com/jerus-org/cull-gmail/pull/156
[#157]: https://github.com/jerus-org/cull-gmail/pull/157
[#158]: https://github.com/jerus-org/cull-gmail/pull/158
[#159]: https://github.com/jerus-org/cull-gmail/pull/159
[#160]: https://github.com/jerus-org/cull-gmail/pull/160
[#161]: https://github.com/jerus-org/cull-gmail/pull/161
[#162]: https://github.com/jerus-org/cull-gmail/pull/162
[#163]: https://github.com/jerus-org/cull-gmail/pull/163
[#170]: https://github.com/jerus-org/cull-gmail/pull/170
[#171]: https://github.com/jerus-org/cull-gmail/pull/171
[#165]: https://github.com/jerus-org/cull-gmail/pull/165
[#166]: https://github.com/jerus-org/cull-gmail/pull/166
[#167]: https://github.com/jerus-org/cull-gmail/pull/167
[#168]: https://github.com/jerus-org/cull-gmail/pull/168
[#169]: https://github.com/jerus-org/cull-gmail/pull/169
[#172]: https://github.com/jerus-org/cull-gmail/pull/172
[#173]: https://github.com/jerus-org/cull-gmail/pull/173
[#174]: https://github.com/jerus-org/cull-gmail/pull/174
[#175]: https://github.com/jerus-org/cull-gmail/pull/175
[#176]: https://github.com/jerus-org/cull-gmail/pull/176
[#177]: https://github.com/jerus-org/cull-gmail/pull/177
[#178]: https://github.com/jerus-org/cull-gmail/pull/178
[#183]: https://github.com/jerus-org/cull-gmail/pull/183
[#184]: https://github.com/jerus-org/cull-gmail/pull/184
[#179]: https://github.com/jerus-org/cull-gmail/pull/179
[#180]: https://github.com/jerus-org/cull-gmail/pull/180
[#181]: https://github.com/jerus-org/cull-gmail/pull/181
[#189]: https://github.com/jerus-org/cull-gmail/pull/189
[#185]: https://github.com/jerus-org/cull-gmail/pull/185
[#186]: https://github.com/jerus-org/cull-gmail/pull/186
[#187]: https://github.com/jerus-org/cull-gmail/pull/187
[#188]: https://github.com/jerus-org/cull-gmail/pull/188
[#190]: https://github.com/jerus-org/cull-gmail/pull/190
[#193]: https://github.com/jerus-org/cull-gmail/pull/193
[#192]: https://github.com/jerus-org/cull-gmail/pull/192
[#204]: https://github.com/jerus-org/cull-gmail/pull/204
[#194]: https://github.com/jerus-org/cull-gmail/pull/194
[#195]: https://github.com/jerus-org/cull-gmail/pull/195
[#196]: https://github.com/jerus-org/cull-gmail/pull/196
[#197]: https://github.com/jerus-org/cull-gmail/pull/197
[#198]: https://github.com/jerus-org/cull-gmail/pull/198
[#199]: https://github.com/jerus-org/cull-gmail/pull/199
[#200]: https://github.com/jerus-org/cull-gmail/pull/200
[#202]: https://github.com/jerus-org/cull-gmail/pull/202
[#203]: https://github.com/jerus-org/cull-gmail/pull/203
[#212]: https://github.com/jerus-org/cull-gmail/pull/212
[#205]: https://github.com/jerus-org/cull-gmail/pull/205
[#206]: https://github.com/jerus-org/cull-gmail/pull/206
[#207]: https://github.com/jerus-org/cull-gmail/pull/207
[#215]: https://github.com/jerus-org/cull-gmail/pull/215
[#208]: https://github.com/jerus-org/cull-gmail/pull/208
[#209]: https://github.com/jerus-org/cull-gmail/pull/209
[#210]: https://github.com/jerus-org/cull-gmail/pull/210
[#211]: https://github.com/jerus-org/cull-gmail/pull/211
[#213]: https://github.com/jerus-org/cull-gmail/pull/213
[#214]: https://github.com/jerus-org/cull-gmail/pull/214
[#216]: https://github.com/jerus-org/cull-gmail/pull/216
[#217]: https://github.com/jerus-org/cull-gmail/pull/217
[#218]: https://github.com/jerus-org/cull-gmail/pull/218
[#219]: https://github.com/jerus-org/cull-gmail/pull/219
[#220]: https://github.com/jerus-org/cull-gmail/pull/220
[#223]: https://github.com/jerus-org/cull-gmail/pull/223
[#221]: https://github.com/jerus-org/cull-gmail/pull/221
[#222]: https://github.com/jerus-org/cull-gmail/pull/222
[#224]: https://github.com/jerus-org/cull-gmail/pull/224
[#225]: https://github.com/jerus-org/cull-gmail/pull/225
[#234]: https://github.com/jerus-org/cull-gmail/pull/234
[#226]: https://github.com/jerus-org/cull-gmail/pull/226
[#227]: https://github.com/jerus-org/cull-gmail/pull/227
[#228]: https://github.com/jerus-org/cull-gmail/pull/228
[#229]: https://github.com/jerus-org/cull-gmail/pull/229
[#230]: https://github.com/jerus-org/cull-gmail/pull/230
[#231]: https://github.com/jerus-org/cull-gmail/pull/231
[#233]: https://github.com/jerus-org/cull-gmail/pull/233
[#235]: https://github.com/jerus-org/cull-gmail/pull/235
[#244]: https://github.com/jerus-org/cull-gmail/pull/244
[#243]: https://github.com/jerus-org/cull-gmail/pull/243
[#237]: https://github.com/jerus-org/cull-gmail/pull/237
[#238]: https://github.com/jerus-org/cull-gmail/pull/238
[#239]: https://github.com/jerus-org/cull-gmail/pull/239
[#240]: https://github.com/jerus-org/cull-gmail/pull/240
[#241]: https://github.com/jerus-org/cull-gmail/pull/241
[#242]: https://github.com/jerus-org/cull-gmail/pull/242
[#245]: https://github.com/jerus-org/cull-gmail/pull/245
[#253]: https://github.com/jerus-org/cull-gmail/pull/253
[#252]: https://github.com/jerus-org/cull-gmail/pull/252
[#246]: https://github.com/jerus-org/cull-gmail/pull/246
[#255]: https://github.com/jerus-org/cull-gmail/pull/255
[#256]: https://github.com/jerus-org/cull-gmail/pull/256
[#257]: https://github.com/jerus-org/cull-gmail/pull/257
[#247]: https://github.com/jerus-org/cull-gmail/pull/247
[#248]: https://github.com/jerus-org/cull-gmail/pull/248
[#258]: https://github.com/jerus-org/cull-gmail/pull/258
[#249]: https://github.com/jerus-org/cull-gmail/pull/249
[#251]: https://github.com/jerus-org/cull-gmail/pull/251
[0.1.13]: https://github.com/jerus-org/cull-gmail/compare/v0.1.12...v0.1.13
[0.1.12]: https://github.com/jerus-org/cull-gmail/compare/v0.1.11...v0.1.12
[0.1.11]: https://github.com/jerus-org/cull-gmail/compare/v0.1.10...v0.1.11
[0.1.10]: https://github.com/jerus-org/cull-gmail/compare/v0.1.9...v0.1.10
[0.1.9]: https://github.com/jerus-org/cull-gmail/compare/v0.1.8...v0.1.9
[0.1.8]: https://github.com/jerus-org/cull-gmail/compare/v0.1.7...v0.1.8
[0.1.7]: https://github.com/jerus-org/cull-gmail/compare/v0.1.6...v0.1.7
[0.1.6]: https://github.com/jerus-org/cull-gmail/compare/v0.1.5...v0.1.6
[0.1.5]: https://github.com/jerus-org/cull-gmail/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/jerus-org/cull-gmail/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/jerus-org/cull-gmail/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/jerus-org/cull-gmail/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/jerus-org/cull-gmail/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/jerus-org/cull-gmail/compare/v0.0.16...v0.1.0
[0.0.16]: https://github.com/jerus-org/cull-gmail/compare/v0.0.15...v0.0.16
[0.0.15]: https://github.com/jerus-org/cull-gmail/compare/v0.0.14...v0.0.15
[0.0.14]: https://github.com/jerus-org/cull-gmail/compare/v0.0.13...v0.0.14
[0.0.13]: https://github.com/jerus-org/cull-gmail/compare/v0.0.12...v0.0.13
[0.0.12]: https://github.com/jerus-org/cull-gmail/compare/v0.0.11...v0.0.12
[0.0.11]: https://github.com/jerus-org/cull-gmail/compare/v0.0.10...v0.0.11
[0.0.10]: https://github.com/jerus-org/cull-gmail/compare/v0.0.9...v0.0.10
[0.0.9]: https://github.com/jerus-org/cull-gmail/compare/v0.0.8...v0.0.9
[0.0.8]: https://github.com/jerus-org/cull-gmail/compare/v0.0.7...v0.0.8
[0.0.7]: https://github.com/jerus-org/cull-gmail/compare/v0.0.6...v0.0.7
[0.0.6]: https://github.com/jerus-org/cull-gmail/compare/v0.0.5...v0.0.6
[0.0.5]: https://github.com/jerus-org/cull-gmail/compare/v0.0.4...v0.0.5
[0.0.4]: https://github.com/jerus-org/cull-gmail/compare/v0.0.3...v0.0.4
[0.0.3]: https://github.com/jerus-org/cull-gmail/compare/v0.0.2...v0.0.3
[0.0.2]: https://github.com/jerus-org/cull-gmail/compare/v0.0.1...v0.0.2
[0.0.1]: https://github.com/jerus-org/cull-gmail/releases/tag/v0.0.1
