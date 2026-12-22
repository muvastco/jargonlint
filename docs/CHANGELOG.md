# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.7.10](https://github.com/muvastco/jargonlint/compare/v0.7.9...v0.7.10) - 2026-12-22

### Added

- *(plugin)* use a list or a table before a rewrite ([#116](https://github.com/muvastco/jargonlint/pull/116))

### Changed

- *(readme)* make the docs table short ([#119](https://github.com/muvastco/jargonlint/pull/119))
- *(readme)* start at Start, and keep the rest on the site ([#118](https://github.com/muvastco/jargonlint/pull/118))

### Fixed

- *(syntax)* keep a comment after a site block brace ([#115](https://github.com/muvastco/jargonlint/pull/115))

## [0.7.9](https://github.com/muvastco/jargonlint/compare/v0.7.8...v0.7.9) - 2026-12-20

### Added

- *(git)* add a commit suffix key that the subject limit skips ([#110](https://github.com/muvastco/jargonlint/pull/110))
- *(config)* add four keys for a swap from cspell ([#112](https://github.com/muvastco/jargonlint/pull/112))

## [0.7.8](https://github.com/muvastco/jargonlint/compare/v0.7.7...v0.7.8) - 2026-12-15

### Added

- *(plugin)* guard the config, and let init fill terms ([#106](https://github.com/muvastco/jargonlint/pull/106))
- *(site)* make CI the point of the When page ([#104](https://github.com/muvastco/jargonlint/pull/104))

### Fixed

- *(prune)* count the words in file names ([#107](https://github.com/muvastco/jargonlint/pull/107))

## [0.7.7](https://github.com/muvastco/jargonlint/compare/v0.7.6...v0.7.7) - 2026-12-15

### Added

- *(site)* add a page for each tool, and fix the copy button ([#101](https://github.com/muvastco/jargonlint/pull/101))

## [0.7.6](https://github.com/muvastco/jargonlint/compare/v0.7.5...v0.7.6) - 2026-12-14

### Added

- *(action)* add a GitHub Action to run the lint in CI ([#94](https://github.com/muvastco/jargonlint/pull/94))
- *(site)* add a footer, a reading level page and a count note ([#96](https://github.com/muvastco/jargonlint/pull/96))
- *(cli)* add a where command to print the binary path ([#95](https://github.com/muvastco/jargonlint/pull/95))

## [0.7.5](https://github.com/muvastco/jargonlint/compare/v0.7.4...v0.7.5) - 2026-12-13

### Added

- *(site)* add a page on each problem, with its sources ([#91](https://github.com/muvastco/jargonlint/pull/91))

## [0.7.4](https://github.com/muvastco/jargonlint/compare/v0.7.3...v0.7.4) - 2026-12-13

### Fixed

- *(plugin)* pass the checks of the Claude plugin list ([#87](https://github.com/muvastco/jargonlint/pull/87))

## [0.7.3](https://github.com/muvastco/jargonlint/compare/v0.7.2...v0.7.3) - 2026-12-13

### Added

- *(site)* add five parent pages and a copy button ([#84](https://github.com/muvastco/jargonlint/pull/84))

## [0.7.2](https://github.com/muvastco/jargonlint/compare/v0.7.1...v0.7.2) - 2026-12-13

### Fixed

- *(strip)* check each cut with the language from before the cut ([#80](https://github.com/muvastco/jargonlint/pull/80))

## [0.7.1](https://github.com/muvastco/jargonlint/compare/v0.7.0...v0.7.1) - 2026-12-13

### Changed

- *(repo)* add the docs for people who help ([#74](https://github.com/muvastco/jargonlint/pull/74))

## [0.7.0](https://github.com/muvastco/jargonlint/compare/v0.6.1...v0.7.0) - 2026-12-13

### Added

- *(git)* lint commit text and branch names ([#72](https://github.com/muvastco/jargonlint/pull/72))
- *(install)* [**breaking**] add install.sh and drop the plugin launcher ([#71](https://github.com/muvastco/jargonlint/pull/71))
- *(words)* [**breaking**] check short words and drop "it" from the base list ([#66](https://github.com/muvastco/jargonlint/pull/66))

### Removed

- *(config)* [**breaking**] drop the rules table from config and model ([#70](https://github.com/muvastco/jargonlint/pull/70))

## [0.6.1](https://github.com/muvastco/jargonlint/compare/v0.6.0...v0.6.1) - 2026-12-12

### Fixed

- *(docs)* call the names doc Paths in the README and drop an It ([#64](https://github.com/muvastco/jargonlint/pull/64))

## [0.5.0](https://github.com/muvastco/jargonlint/compare/v0.4.2...v0.5.0) - 2026-12-12

### Security

- *(security)* [**breaking**] add SECURITY.md and close the holes it lists ([#58](https://github.com/muvastco/jargonlint/pull/58))

## [0.4.2](https://github.com/muvastco/jargonlint/compare/v0.4.1...v0.4.2) - 2026-12-12

### Fixed

- *(hunt)* fix 29 bugs from a repo and plugin eval hunt ([#56](https://github.com/muvastco/jargonlint/pull/56))

## [0.4.0](https://github.com/muvastco/jargonlint/compare/v0.3.17...v0.4.0) - 2026-12-11

### Added

- *(words)* [**breaking**] add terms, move model kinds and fix repo hunt bugs ([#52](https://github.com/muvastco/jargonlint/pull/52))

## [0.3.17](https://github.com/muvastco/jargonlint/compare/v0.3.16...v0.3.17) - 2026-12-10

### Added

- *(site)* add jargonlint.com, its infra and the swap command ([#44](https://github.com/muvastco/jargonlint/pull/44))

## [0.3.16](https://github.com/muvastco/jargonlint/compare/v0.3.15...v0.3.16) - 2026-12-08

### Fixed

- *(grade)* end a sentence at an escaped newline in a string ([#42](https://github.com/muvastco/jargonlint/pull/42))

## [0.3.15](https://github.com/muvastco/jargonlint/compare/v0.3.14...v0.3.15) - 2026-12-08

### Added

- *(grade)* grade every file by default and close the gaps ([#40](https://github.com/muvastco/jargonlint/pull/40))

## [0.3.14](https://github.com/muvastco/jargonlint/compare/v0.3.13...v0.3.14) - 2026-12-07

### Added

- *(syntax)* map every Linguist language to a parser ([#38](https://github.com/muvastco/jargonlint/pull/38))

## [0.3.12](https://github.com/muvastco/jargonlint/compare/v0.3.11...v0.3.12) - 2026-12-07

### Changed

- *(readme)* tell the jargon story, compare tools ([#33](https://github.com/muvastco/jargonlint/pull/33))

## [0.3.11](https://github.com/muvastco/jargonlint/compare/v0.3.10...v0.3.11) - 2026-12-07

### Added

- *(names)* name rules, comment strip and faster runs ([#31](https://github.com/muvastco/jargonlint/pull/31))

## [0.3.10](https://github.com/muvastco/jargonlint/compare/v0.3.9...v0.3.10) - 2026-12-06

### Added

- *(syntax)* own parsers and 223 supported file types ([#29](https://github.com/muvastco/jargonlint/pull/29))

## [0.3.9](https://github.com/muvastco/jargonlint/compare/v0.3.8...v0.3.9) - 2026-12-02

### Added

- *(syntax)* lint code by its tree-sitter spans ([#26](https://github.com/muvastco/jargonlint/pull/26))

## [0.3.8](https://github.com/muvastco/jargonlint/compare/v0.3.7...v0.3.8) - 2026-12-02

### Changed

- *(repo)* point GitHub paths at muvastco/jargonlint ([#22](https://github.com/muvastco/jargonlint/pull/22))

## [0.3.7](https://github.com/MitchellRhysHall/jargonlint/compare/v0.3.6...v0.3.7) - 2026-12-01

### Changed

- *(readme)* add CI and release-plz status badges ([#20](https://github.com/MitchellRhysHall/jargonlint/pull/20))

## [0.3.6](https://github.com/MitchellRhysHall/jargonlint/compare/v0.3.5...v0.3.6) - 2026-12-01

### Changed

- *(readme)* say the plugin gets the tool, restyle the header" ([#18](https://github.com/MitchellRhysHall/jargonlint/pull/18))

## [0.3.5](https://github.com/MitchellRhysHall/jargonlint/compare/v0.3.4...v0.3.5) - 2026-12-01

### Added

- *(plugin)* fetch a prebuilt jargonlint on first run ([#16](https://github.com/MitchellRhysHall/jargonlint/pull/16))

## [0.3.4](https://github.com/MitchellRhysHall/jargonlint/compare/v0.3.3...v0.3.4) - 2026-12-01

### Added

- *(cli)* add --list-files and plugin commands, rewrite README ([#14](https://github.com/MitchellRhysHall/jargonlint/pull/14))

## [0.3.3](https://github.com/MitchellRhysHall/jargonlint/compare/v0.3.2...v0.3.3) - 2026-12-01

### Changed

- *(readme)* center the banner and drop the PNG renders ([#12](https://github.com/MitchellRhysHall/jargonlint/pull/12))

## [0.3.2](https://github.com/MitchellRhysHall/jargonlint/compare/v0.3.1...v0.3.2) - 2026-12-01

### Changed

- *(readme)* add a banner and the release bot avatar ([#10](https://github.com/MitchellRhysHall/jargonlint/pull/10))

## [0.3.1](https://github.com/MitchellRhysHall/jargonlint/compare/v0.3.0...v0.3.1) - 2026-11-30

### Fixed

- *(plugin)* move the plugin into its own folder

## [0.3.0](https://github.com/MitchellRhysHall/jargonlint/compare/v0.2.1...v0.3.0) - 2026-11-30

### Added

- *(readability)* count every explicit negative word
- *(init)* write the most used settings at their defaults
- *(readability)* [**breaking**] rename max_nots to max_negative_words
- *(config)* give the byte settings real defaults
- *(init)* write the byte settings at their defaults
- *(config)* add max_file_bytes and file size skips
- *(readability)* flag long sentences and too many nots
- *(init)* [**breaking**] write only the base words that some file uses
- *(output)* add -f words to list each word hit once
- *(lint)* [**breaking**] tag unknown words as a name or as text
- *(skill)* ship /jargonlint as a Claude Code plugin
- *(config)* [**breaking**] group settings into one table per job
- *(config)* [**breaking**] rename config keys and flags to say what they do
- *(config)* [**breaking**] rename word length keys to skip_words_*
- *(init)* write max_word_length to new configs
- *(config)* default max_word_length to 30
- *(config)* add max_word_length setting

### Changed

- *(readme)* add install lines for other agents
- *(skill)* use -f words, init and the new sentence checks
- *(assets)* add plain English sources and notice
- *(cli)* cover the word length flags and finish the renames

### Fixed

- *(init)* turn on the sentence checks for the files it lints

## [0.2.1](https://github.com/MitchellRhysHall/jargonlint/compare/v0.2.0...v0.2.1) - 2026-11-30

### Changed

- *(crate)* reword crates.io description

## [0.2.0](https://github.com/MitchellRhysHall/jargonlint/compare/v0.1.1...v0.2.0) - 2026-11-30

### Added

- *(prune)* rename --places to --uses
- *(prune)* mark each use as text or a name
- *(prune)* drop words whose base form is allowed
- *(prune)* drop words used only in matching files
- *(prune)* add a dry run that keeps the config
- *(prune)* list the places that use each word to drop
- *(walk)* add a gitignore config key
- *(init)* write a starter config with the base words
- *(assets)* add the 12dicts base word list
- *(prune)* drop words by syllable count
- *(config)* validate config values with garde
- *(cli)* add --longer-than filter to prune
- *(cli)* add prune subcommand to cull rare allowed words

### Changed

- *(readme)* drop the build failure sentence
- *(readme)* say what fails the build
- *(readme)* smooth clunky wording
- *(readme)* say how to install the agent skill
- *(readme)* document the gitignore key
- *(words)* drop prose and stray from the allowed list
- *(readme)* lower the reading grade to 7
- *(words)* prune words used at most twice
- *(words)* prune rare words of three or more syllables
- *(readme)* document init and the 12dicts list
- *(models)* rename findings to hits
- *(readme)* say jargonlint lints any text file
- *(properties)* add proptest and fold the random word test into it
- *(words)* split case by hand with no allocation, drop heck
- *(config)* read only exit and file rules before the user config
- *(text)* swap pulldown-cmark for regex, split words with heck

### Fixed

- *(text)* drop sentences with no letter at a sentence end
- *(syllables)* keep the least count for dictionary words
- *(text)* harden the regex prose pass for any file type
