# Dependency admission · `rec:common:dependency-admission`

**Decision (Local support graph)** · `dec:common:local-graph` The workspace contains three packages. cli-common reaches pn-environment-context by local path; pn-testkit is development support. `tracing-opentelemetry` is a development dependency of cli-common, matching its test-only use; consumers' protected-package closures lose it when they pin this commit. No package obtains a Cargo or build-generation input from a repository consuming pn-common (`inv:common:dependency-direction`).

**Argument (Revision selection)** · `arg:common:revision-selection` A consumer pins one full public pn-common commit for the support crates it uses, preserving source identity and feature selection through its own lock. The package versions identify the API edition and do not replace the commit pin. A private candidate cannot yet be used as a public source (`rule:practice:consumer-notice`).

**Fact (Selected admission evidence)** · `fact:common:admission-evidence` The direct registry sources were examined against the published sparse index on 2026-12-04. The locked resolution has 143 packages: three local support packages and 140 packages from the crates.io registry source, with no Git source, foreign local path or missing licence metadata. The isolated selected checkout built, passed all-target Clippy and tests, doctests and package feature checks with Rust 1.102.0-nightly on x86_64-unknown-linux-gnu; this demonstrates compiler compatibility for the selected graph, including transitive packages that omit a declared rust-version. A later source or feature change renews this review (`dec:common:local-graph`).

|Direct registry dependency|Selected|Latest stable found|Selected licence|Declared Rust floor|
|--------------------------|-------:|------------------:|----------------|-------------------|
|bytes|1.12.1|1.12.2|MIT|1.57|
|clap|4.6.7|4.6.10|MIT OR Apache-2.0|1.85|
|futures-executor|0.3.34|0.3.34|MIT OR Apache-2.0|1.71|
|http|1.5.0|1.6.0|MIT OR Apache-2.0|1.57.0|
|metrics|0.24.6|0.25.1|MIT|1.71.1|
|opentelemetry|0.33.1|0.33.1|Apache-2.0|1.75.0|
|opentelemetry-http|0.33.1|0.33.1|Apache-2.0|1.75.0|
|opentelemetry-otlp|0.33.1|0.33.1|Apache-2.0|1.75.0|
|opentelemetry_sdk|0.33.1|0.33.1|Apache-2.0|1.75.0|
|proc-macro2|1.0.107|1.0.107|MIT OR Apache-2.0|1.71|
|proptest|1.12.0|1.12.0|MIT OR Apache-2.0|1.88|
|quote|1.0.47|1.0.47|MIT OR Apache-2.0|1.71|
|secrecy|0.10.3|0.10.3|Apache-2.0 OR MIT|1.60|
|serde|1.0.229|1.0.229|MIT OR Apache-2.0|1.56|
|serde_core|1.0.229|1.0.229|MIT OR Apache-2.0|1.56|
|serde_json|1.0.154|1.0.154|MIT OR Apache-2.0|1.71|
|sha2|0.11.1|0.11.3|MIT OR Apache-2.0|1.88|
|syn|3.0.10|3.0.10|MIT OR Apache-2.0|1.71|
|tempfile|3.27.0|3.27.0|MIT OR Apache-2.0|1.63|
|thiserror|2.0.21|2.0.21|MIT OR Apache-2.0|1.77|
|tracing|0.1.44|0.1.44|MIT|1.65.0|
|tracing-opentelemetry|0.34.0|0.34.0|MIT|1.75.0|
|tracing-subscriber|0.3.23|0.3.23|MIT|1.65.0|

**Decision (Held direct selections)** · `dec:common:held-selections` The metrics 0.24 line is held while the source consumer's declared metric-series shape is transferred: changing the instrument API and measure construction during that transfer would change the reviewed series contract. The hold ends when the 0.25 line passes the series and observation controls with consumer notice. Exact http 1.5.0 keeps one HTTP type identity with the source consumer during its coordinated pin change; its hold ends when that consumer's selected graph and transport controls admit 1.6.0. Exact sha2 0.11.1 keeps the reviewed zeroizing digest path for fixture and artifact addresses; its hold ends when 0.11.3 passes digest vectors and erasure review. These are explicit temporary admissions for versions upstream has passed, not claims that an existing lock alone warrants them (`fact:common:admission-evidence`).

**Caveat (Offline inputs)** · `cav:common:offline-provisioning` An offline consumer needs the selected Git object and Cargo-ready source cache, registry archives and resolution metadata for its exact lock. A bare Git mirror alone is not Cargo's Git cache; a path override changes the admitted source identity (`arg:common:revision-selection`).

## Admitted registry lock set · `sec:common:admitted-registry`

**Fact (Registry admission)** · `fact:common:registry-admission` The table records the admitted name, version and checksum for every registry package in this commit's lock. The entry compares every locked registry row with this set and refuses an unreviewed name, version or checksum; a changed lock renews admission before its gate can pass (`fact:common:admission-evidence`).

|Registry package|Version|Checksum|
|----------------|-------|--------|
|aho-corasick|1.1.5|c982642fa9e8606056828ee9a8505737230110bb1099153c79efe865c59d12ba|
|anstream|1.0.0|824a212faf96e9acacdbd09febd34438f8f711fb84e09a8916013cd7815ca28d|
|anstyle|1.0.14|940b3a0ca603d1eade50a4846a2afffd5ef57a9feac2c0e2ec2e14f9ead76000|
|anstyle-parse|1.0.0|52ce7f38b242319f7cabaa6813055467063ecdc9d355bbb4ce0c68908cd8130e|
|anstyle-query|1.1.5|40c48f72fd53cd289104fc64099abca73db4166ad86ea0b4341abe65af83dadc|
|anstyle-wincon|3.0.11|291e6a250ff86cd4a820112fb8898808a366d8f9f58ce16d1f538353ad55747d|
|anyhow|1.0.104|330a5ed07fa54e4702c9d6c4174f74427fc0ef6e214bbd677ae50a5099946470|
|async-trait|0.1.92|82f6aeea286b8eb4dd3431a1be1b59d290ace00f5bfd8e2a159bc2a05e2c1667|
|autocfg|1.5.1|f2032f911046de80f0a198e0901378627c33f59ea0ac00e363d481118bd70a53|
|bit-set|0.11.1|56d87354e4229f54a44f7bf2435906a4656dba36026ab6eaca629a2c436a691c|
|bit-vec|0.10.1|5727b15fa97d4f4fee0a3b7c3d550ed0269f54329207b86388de918604e31269|
|bitflags|2.13.2|3ded4057c258ba199e2d26386d3af3780957ecaee6c4ef4041c6b4b8b97c0b06|
|block-buffer|0.12.1|d2f6c7dbe95a6ed67ad9f18e57daf93a2f034c524b99fd2b76d18fdfeb6660aa|
|borsh|1.8.1|553c5d846a6ba5150c65e3b1b8ec073bcf1abc20f9b7220de384a4443ea4e20a|
|borsh-derive|1.8.1|12cdfe656708a01f89b451a7d36466e6fe6c414de0aa18fc54f864f6f9ca9f56|
|bumpalo|3.20.3|72f5acc6cb2ba439de613abc23857ec3d78374d8ed5ac84e9d11336e87da8649|
|bytes|1.12.1|fc652a48c352aef3ea3aed32080501cf3ef6ed5da78602a020c991775b0aff04|
|cfg-if|1.0.5|4e7648175b45a9a48536d676f68d918270699102aa8dab5496df06904c914600|
|cfg_aliases|0.2.2|f079e83a288787bcd14a6aea84cee5c87a67c5a3e660c30f557a3d24761b3527|
|chacha20|0.10.2|65c35e4b699c7e15ccbe7ee35c005e4fc0a278d22238a2857e6ce2dadeda1b06|
|clap|4.6.7|aa8876b300ab35ba921adea3dfd70157a46249b33f95c9084ae5709785478946|
|clap_builder|4.6.7|ec0797fb7aeb1406c84efac526901f7ec3ead2124f946b494e72879d4b54704d|
|clap_derive|4.6.7|f9c751b79415d4e559e3d1fcf128e09e720eb673a06d26cf6f392d37d75b66e0|
|clap_lex|1.1.1|1c133bc6a41be0d194c306b5506d15e6feeea7b1d6604bd3f8310dfb2ca96486|
|colorchoice|1.0.5|1d07550c9036bf2ae0c684c4297d503f838287c83c53686d05370d0e139ae570|
|core_detect|1.0.0|7f8f80099a98041a3d1622845c271458a2d73e688351bf3cb999266764b81d48|
|cpufeatures|0.3.1|5ca28b0ae3115b884660db4118d803791fd6756b6e88f39c0f3f7859060d7566|
|crypto-common|0.2.2|ce6e4c961d6cd6c9a86db418387425e8bdeaf05b3c8bc1411e6dca4c252f1453|
|digest|0.11.3|f1dd6dbb5841937940781866fa1281a1ff7bd3bf827091440879f9994983d5c2|
|either|1.19.0|0e9c71c2167ca323c882b99918929403426e2373ea17242ff5653e0d5e1058be|
|equivalent|1.0.3|00d174d5400e5e8fd687ad1049e2f578285fa914201b1af7e8b112a4546bd826|
|errno|0.3.14|39cab71617ae0d63f51a36d69f866391735b51691dbda63cf6f96d042b63efeb|
|fastrand|2.5.0|da7c62ceae207dd37ea5b845da6a0696c799f85e97da1ab5b7910be3c1c80223|
|fnv|1.0.7|3f9eec918d3f24069decb9af1554cad7c880e2da24a9afd88aca000531ab82c1|
|futures-channel|0.3.34|b1f9e3d69d39e4862ffed03ed071a76f9a13ba1d9109d355b0f0aa6b15e393c4|
|futures-core|0.3.34|92d699e522242e69e3003b94ecc1f960f3a5e015aa7c5d7486e65ad01dd94f5e|
|futures-executor|0.3.34|031b47cf1a3c6cc8bc2fc76cd437f521619387907d469316e7c0bc278f1f5432|
|futures-macro|0.3.34|9fb9654ba8355388abeb8dcb4fc62f511300867002afc858860463bdd9fe0c44|
|futures-sink|0.3.34|1944426bf7d03f1d14f708785e4b33efd750b36d48a157b836b3efc15ede8e1d|
|futures-task|0.3.34|cd417de3d1d015fc3bfd2b1ea46dfc7bab72ef86f1cc7cc9c78e728b34a6d1fd|
|futures-util|0.3.34|0d50a92467f8ba5dd6e3ee5d4bd04d73ab2e4e1c44474a0674821dfce14b79bc|
|getrandom|0.3.4|899def5c37c4fd7b2664648c28120ecec138e4d395b459e5ca34f9cce2dd77fd|
|getrandom|0.4.3|300e883d756b2e4ec94e02791f39b04b522276138852cfc41d9fb7e904106099|
|hashbrown|0.17.1|ed5909b6e89a2db4456e54cd5f673791d7eca6732202bbf2a9cc504fe2f9b84a|
|heck|0.5.0|2304e00983f87ffb38b55b444b5e3b60a884b5d30c0fca7d82fe33449bbe55ea|
|http|1.5.0|918d3568bebf352712bc2ef3d46a8bcf1a75b373be6539de198e9105cbbf9ce0|
|httpdate|1.0.3|df3b46402a9d5adb4c86a0cf463f42e19994e3ee891101b1841f30a545cb49a9|
|hybrid-array|0.4.15|27f864f10dfb56725ce5ce5472bc52252c8f93a4ab86327122cebf62c5f59a17|
|indexmap|2.14.2|cc4e190f5d26ca7051642629da2c52fc03bde85a03197c99408dcd291734c855|
|is_terminal_polyfill|1.70.2|a6cb138bb79a146c1bd460005623e142ef0181e3d0219cb493e02f7d08a35695|
|itertools|0.13.0|413ee7dfc52ee1a4949ceeb7dbc8a33f2d6c088194d9f922fb8318faf1f01186|
|itoa|1.0.18|8f42a60cbdf9a97f5d2305f08a87dc4e09308d1276d28c869c684d7777685682|
|js-sys|0.3.106|7883d941dae510fb2d978fc3fe018c71c9e2892fd38854de3e8b92c2e5ad9cc5|
|lazy_static|1.5.1|20870f649af7073d53e38067b2a84312175d56ea15217e1b15bc83506ec50afb|
|libc|0.2.191|65cd87c9a6d60536580b316ad985726104730a5151c99845f2490428ef91240a|
|linux-raw-sys|0.12.1|32a66949e030da00e8c7d4434b251670a91556f4144941d37452769c25d58a53|
|log|0.4.34|f9f8bd3e56ce4dfc153cf470fffbfa98c7620958b312ca5c3a4b8d5181fd13c6|
|matchers|0.2.0|d1525a2a28c7f4fa0fc98bb91ae755d1e2d1505079e05539e35bc876b5d65ae9|
|memchr|2.8.3|cf8baf1c55e62ffcace7a9f06f4bd9cd3f0c4beb022d3b367256b91b87513d98|
|metrics|0.24.6|89550ee9f79e88fef3119de263694973a8adb26c21d75322164fb8c493039fe2|
|nu-ansi-term|0.50.3|7957b9740744892f114936ab4a57b3f487491bbeafaf8083688b16841a4240e5|
|num-traits|0.2.19|071dfc062690e90b734c0b2273ce72ad0ffa95f0c74596bc250dcfd960262841|
|once_cell|1.21.4|9f7c3e4beb33f85d45ae3e3a1792185706c8e16d043238c593331cc7cd313b50|
|once_cell_polyfill|1.70.2|384b8ab6d37215f3c5301a95a4accb5d64aa607f1fcb26a11b5303878451b4fe|
|opentelemetry|0.33.1|8c1f1a6ac9c875a4941e4c7c085b61e8f4daa326de03b4701768c3491a6ad9ee|
|opentelemetry-http|0.33.1|302249bd8ee804789faaa7b5b2cbf79bc61cb864714079c644e3828af5b7e811|
|opentelemetry-otlp|0.33.1|0756af24841e367128ef31c831999937b8b5c5197d47914590d8f4e2e88c2e1a|
|opentelemetry-proto|0.33.1|d576f5dddc3299341bcd85a04be17b2564844c0c9563214f02d85f2524d1afae|
|opentelemetry_sdk|0.33.1|372a912db2974d1990207006fd0e3aa0ef3fd4ad3be43c65cfaadf2206866061|
|percent-encoding|2.3.2|9b4f627cb1b25917193a259e49bdad08f671f8d9708acfd5fe0a8c1455d87220|
|pin-project-lite|0.2.17|a89322df9ebe1c1578d689c92318e070967d1042b512afbe49518723f4e6d5cd|
|portable-atomic|1.15.0|05c8b63e8d9609db387f0324918f81d68fe27748f084ef092fb35954d0539a85|
|ppv-lite86|0.2.21|85eae3c4ed2f50dcfe72643da4befc30deadb458a9b590d720cde2f2b1e97da9|
|proc-macro-crate|3.5.0|e67ba7e9b2b56446f1d419b1d807906278ffa1a658a8a5d8a39dcb1f5a78614f|
|proc-macro2|1.0.107|985e7ec9bb745e6ce6535b544d84d6cd6f7ad8bd711c398938ae983b91a766d9|
|proptest|1.12.0|b8530004ccb15eae51c7e40009fbe317f341f804db54dc033eec1c50be28cfa0|
|prost|0.14.4|528ac67416ff8646872a3c02cad9cc4ee5dc9f9540c9b10771855c95cb2e5ae1|
|prost-derive|0.14.4|b570b25f7617e43d59005d0990ccb79e950a423952cea19671b7a876da390adf|
|quick-error|1.2.3|a1d01941d82fa2ab50be1e79e6714289dd7cde78eba4c074bc5a4374f650dfe0|
|quote|1.0.47|1fbf4db142a473a8d80c26bbf18454ed458bf8d26c8219c331daecfdbd079001|
|r-efi|5.3.0|69cdb34c158ceb288df11e18b4bd39de994f6657d83847bdffdbd7f346754b0f|
|r-efi|6.0.0|f8dcc9c7d52a811697d2151c701e0d08956f92b0e24136cf4cf27b57a6a0d9bf|
|rand|0.10.3|65c9fb96cbc91e3478eaae79a69fcd3f1ae4ad052e471fe6732fff548984b4af|
|rand|0.9.5|b9ef1d0d795eb7d84685bca4f72f3649f064e6641543d3a8c415898726a57b41|
|rand_chacha|0.9.0|d3022b5f1df60f26e1ffddd6c66e8aa15de382ae63b3a0c1bfc0e4d3e3f325cb|
|rand_core|0.10.1|63b8176103e19a2643978565ca18b50549f6101881c443590420e4dc998a3c69|
|rand_core|0.9.5|76afc826de14238e6e8c374ddcc1fa19e374fd8dd986b0d2af0d02377261d83c|
|rand_xorshift|0.5.0|60aa6af80be32871323012e02e6e65f8a7cc7890931ae421d217ad8fe0df2ccf|
|rapidhash|4.5.1|5da7e78a036ce858e8d55b7e7dc8ba3a88b78350fd2155d3591bbd966b58589e|
|regex-automata|0.4.18|ad8553b9b26413251cbf30e620595c7a41b3887f03da04579c0e6b0d6a06b4b2|
|regex-syntax|0.8.11|d6f6ff9a378485b298a5286656da665ba74413d36db0979633275d2e708145d4|
|rustix|1.1.6|e5e76742e5294153d4dde1207dbec5bdd81eef6fabdc0d2118babadabfd858aa|
|rustversion|1.0.23|cf54715a573b99ac80df0bc206da022bcd442c974952c7b9720069370852e21f|
|rusty-fork|0.3.1|cc6bf79ff24e648f6da1f8d1f011e9cac26491b619e6b9280f2b47f1774e6ee2|
|secrecy|0.10.3|e891af845473308773346dc847b2c23ee78fe442e0472ac50e22a18a93d3ae5a|
|serde|1.0.229|4148590afebada386688f18773da617792bf2ef03ffc1e4cbd2b1d45b023e0ba|
|serde_core|1.0.229|67dca2c9c51e58a4791a4b1ed58308b39c64224d349a935ab5039aa360942a48|
|serde_derive|1.0.229|e7a5d71263a5a7d47b41f6b3f06ba276f10cc18b0931f1799f710578e2309348|
|serde_json|1.0.154|e7e9cc8b1b85264074fbcc02a88680c4096b1e47df8f739dceb03bf482f04bd6|
|sha2|0.11.1|47d7069beb7d6ac7b9acd1039986e73443f24234f41074da099d6f994ac9ad19|
|sharded-slab|0.1.7|f40ca3c46823713e0d4209592e8d6e826aa57e928f09752619fc696c499637f6|
|slab|0.4.12|0c790de23124f9ab44544d7ac05d60440adc586479ce501c1d6d7da3cd8c9cf5|
|smallvec|1.16.3|5b3dc8af474f516a851ff4bd12db780f948b9250ad37211e4eec0bccea54e01b|
|strsim|0.11.1|7da8b5736845d9f2fcb837ea5d9e2628564b3b043a70948a3f0b778838c5fb4f|
|syn|2.0.119|872831b642d1a07999a962a351ed35b955ea2cfc8f3862091e2a240a84f17297|
|syn|3.0.10|4ae9ccbea3a7b0b09443036490c8f34a8b1b760fd345e5c0dae0aac718faea79|
|tempfile|3.27.0|32497e9a4c7b38532efcdebeef879707aa9f794296a4f0244f6f69e9bc8574bd|
|thiserror|2.0.21|09e52cb86a36cede5cb101bf8908837b3e4c6e5e59fe7fd85c23fb56200d189e|
|thiserror-impl|2.0.21|fe5197923287db20a58125f0bc85c062f7f2c892de97b18c356f9efb14b28524|
|thread_local|1.1.10|1ad99c4c6d32803332c548b1af0540b357b3f5fc0be8f6c6bfe8b2e6ae784070|
|toml_datetime|1.1.3+spec-1.1.0|173f25c883cd2176a2d8212155638c0a60d484a9d84546d270866f40f56b6e49|
|toml_edit|0.25.17+spec-1.1.0|e3641d5bbb5349a79e1020a242d251efbc546ad8048d133958323ce9c40a9c9c|
|toml_parser|1.1.5+spec-1.1.0|baa693a8032d7e1cada7d0041e96126df243179ff061456783ac7f12bda4744c|
|tracing|0.1.44|63e71662fa4b2a2c3a26f570f037eb95bb1f85397f3cd8076caed2f026a6d100|
|tracing-attributes|0.1.31|7490cfa5ec963746568740651ac6781f701c9c5ea257c58e057f3ba8cf69e8da|
|tracing-core|0.1.36|db97caf9d906fbde555dd62fa95ddba9eecfd14cb388e4f491a66d74cd5fb79a|
|tracing-log|0.2.0|ee855f1f400bd0e5c02d150ae5de3840039a3f54b025156404e34c23c03f47c3|
|tracing-opentelemetry|0.34.0|0a904802a1b902f43638b677ff2a650847e3b4404101b6c586d648e8c1e3e8fe|
|tracing-serde|0.2.0|704b1aeb7be0d0a84fc9828cae51dab5970fee5088f83d1dd7ee6f6246fc6ff1|
|tracing-subscriber|0.3.23|cb7f578e5945fb242538965c2d0b04418d38ec25c79d160cd279bf0731c8d319|
|typenum|1.20.1|b6f5e870be6c3b371b77fe0ee0bafb859fa4964b4404c27de1d380043c4dda20|
|unarray|0.1.4|eaea85b334db583fe3274d12b4cd1880032beab409c0d774be044d4480ab9a94|
|unicode-ident|1.0.27|a2c754d6c33795a1c324727428e5a7dedb5b06195f9890bdbcba760d3e246563|
|utf8parse|0.2.2|06abde3611657adf66d383f00b093d7faecc7fa57071cce2578660c9f1010821|
|valuable|0.1.1|ba73ea9cf16a25df0c8caa16c51acb937d5712a8429db78a3ee29d5dcacd3a65|
|wait-timeout|0.2.1|09ac3b126d3914f9849036f826e054cbabdc8519970b8998ddaf3b5bd3c65f11|
|wasip2|1.0.4+wasi-0.2.12|b67efb37e106e55ce722a510d6b5f9c17f083e5fc79afc2badeb12cc313d9487|
|wasm-bindgen|0.2.129|9bb54f33acc68fd454578d9820b0bde1a1a3d17aa17bb7b6595806d02886d409|
|wasm-bindgen-macro|0.2.129|2e29d0c35b16e224a7eeb5cd2d25e3e1968fbd65604117b44d3b789d00ee8535|
|wasm-bindgen-macro-support|0.2.129|6f501a8bc3719dba86ef8ae4728879c08001bea749eb1333ac5b91e040e2a6b7|
|wasm-bindgen-shared|0.2.129|23f0c9c52aa7cd7d77769a4cfe2a9adb1b331f489a41d912ce14513d5ab995c6|
|web-time|1.1.0|5a6580f308b1fad9207618087a65c04e7a10bc77e02c8e84e9b00dd4b12fa0bb|
|windows-link|0.2.1|f0805222e57f7521d6a62e36fa9163bc891acd422f971defe97d64e70d0a4fe5|
|windows-sys|0.61.2|ae137229bcbd6cdf0f7b80a31df61766145077ddf49416a728b02cb3921ff3fc|
|winnow|1.0.4|23b97319f7b8343df12cc98938e5c3eb436064524c8d2b4e30a1d3a36eecdf81|
|wit-bindgen|0.57.1|1ebf944e87a7c253233ad6766e082e3cd714b5d03812acc24c318f549614536e|
|zerocopy|0.8.63|e5fe1f8f1b06191a00962174c61aa5005e0bb391a6d80d07e24d115c01a92ed8|
|zerocopy-derive|0.8.63|863ad3ac83293fb4d740aedbfdc9240dd8d1a50c1099acd76ce80ce7c7230c7f|
|zeroize|1.9.1|e13084392c5e4bc371903e2935a5eaeed24905a7511356b883835e18a78f6879|
|zmij|1.0.23|29666d0abbfad1e3dc4dcf6144730dd3a3ab225bbbdac83319345b1b44ccfc1b|
