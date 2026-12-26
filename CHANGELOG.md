# Changelog

## [3.2.1](https://github.com/readur/readur/compare/v3.2.0...v3.2.1) (2026-12-26)


### Miscellaneous Chores

* **container:** Update image sigoden/dufs (v0.47.0 ➔ v0.48.0) ([#1251](https://github.com/readur/readur/issues/1251)) ([6a179f8](https://github.com/readur/readur/commit/6a179f843340f2a2d3f6b8f41b64e2b355940214))
* **github-action:** Update action taiki-e/install-action (v2.91.6 ➔ v2.91.7) ([#1257](https://github.com/readur/readur/issues/1257)) ([b5e2678](https://github.com/readur/readur/commit/b5e26781ae39ff679a2d88596ca0efe0c8691916))
* **npm:** Update dependency @vitejs/plugin-react (6.3.1 ➔ 6.4.0) ([#1254](https://github.com/readur/readur/issues/1254)) ([5da0429](https://github.com/readur/readur/commit/5da04293a09831940201045cd5c56051c2002620))
* **npm:** Update dependency axios (1.22.0 ➔ 1.23.0) ([#1259](https://github.com/readur/readur/issues/1259)) ([1f333f8](https://github.com/readur/readur/commit/1f333f81401d5ea4ee96e86675bb508418313fa0))
* **npm:** Update dependency lucide-react (1.94.0 ➔ 1.95.0) ([#1253](https://github.com/readur/readur/issues/1253)) ([ff2c601](https://github.com/readur/readur/commit/ff2c601c6ba868b2eaef944e49f3f054358c2718))
* **npm:** Update dependency lucide-react (1.95.0 ➔ 1.96.0) ([#1262](https://github.com/readur/readur/issues/1262)) ([926e274](https://github.com/readur/readur/commit/926e2744528a4d50c716c1e8549999fabbb2d8f0))
* **rust:** Update aws-sdk-rust monorepo ([#1225](https://github.com/readur/readur/issues/1225)) ([f5e87f4](https://github.com/readur/readur/commit/f5e87f431dc77d49784dd53c18b2e3371d8d0440))
* **rust:** Update crate rmcp (3.16.0 ➔ 3.17.0) ([#1255](https://github.com/readur/readur/issues/1255)) ([34c4834](https://github.com/readur/readur/commit/34c48343569ff23d0c7d1f2bd2b3be81807c4180))
* **rust:** Update crate thiserror (2.0.21 ➔ 2.0.23) ([#1261](https://github.com/readur/readur/issues/1261)) ([8646692](https://github.com/readur/readur/commit/8646692cadd6a0a277e8ea48ce4fd8e7db4b0069))
* **rust:** Update crate uuid (1.29.3 ➔ 1.30.0) ([#1260](https://github.com/readur/readur/issues/1260)) ([600906c](https://github.com/readur/readur/commit/600906c0faa059630e26e59ce4930138bb047832))
* **rust:** Update crate zip (9.10.0 ➔ 9.10.1) ([#1258](https://github.com/readur/readur/issues/1258)) ([f5a997a](https://github.com/readur/readur/commit/f5a997aba7afd6bfb363ba17052f8e0e9b27f625))

## [3.2.0](https://github.com/readur/readur/compare/v3.1.7...v3.2.0) (2026-12-25)


### Features

* **library:** filter by any metadata field ([31d81cf](https://github.com/readur/readur/commit/31d81cff186543fb8d713d8d9dae346e15559e36))
* **library:** offer bulk metadata editing in the library and search ([3ecdf4e](https://github.com/readur/readur/commit/3ecdf4e6efd8632fa0299ee21da0a08fe921fba7))
* **library:** set metadata on several documents ([44c3e8a](https://github.com/readur/readur/commit/44c3e8abde739fcc9e4c69c92a7eb0eaff398cb4))
* **mcp:** expose label metadata through MCP tools ([210381f](https://github.com/readur/readur/commit/210381f3469380aa01b4958f8b443221cd9d7f58))
* **metadata:** add label-scoped document metadata API ([2c889e0](https://github.com/readur/readur/commit/2c889e0a43b82591eb7d61f24a99e7573555f616))
* **metadata:** add metadata filters, facets and library filters ([1a8fd99](https://github.com/readur/readur/commit/1a8fd99148050045646793689e1c8c744b4d4225))
* **metadata:** add metadata settings and drawer editor ([1be7099](https://github.com/readur/readur/commit/1be70999963e6f2e752a2d90210f9f5695d685a1))
* **metadata:** change individual values, on one or many documents ([667f3d1](https://github.com/readur/readur/commit/667f3d1e6c31e1d2a3986d2506f713953b1e7856))
* **metadata:** custom document metadata with typed filters and bulk editing ([069ccb9](https://github.com/readur/readur/commit/069ccb9443871cba3dbc7ab877a6e4366748f3e6))
* **metadata:** filter by ranges, text and several fields ([5a2c652](https://github.com/readur/readur/commit/5a2c6529304c580cbe07f6d6bde3b86efe4e0784))


### Bug Fixes

* **api:** let administrators read any document's labels, and say what a refused search or value was ([577e902](https://github.com/readur/readur/commit/577e9027d04eb9275039044660212c172ff5f3c2))
* **comments:** ask before the document drawer drops an unposted comment ([0087a23](https://github.com/readur/readur/commit/0087a23bf91ffdf0c7d42364aef226c416aab1c8))
* **comments:** ignore answers from before a posted comment was stored ([125c0db](https://github.com/readur/readur/commit/125c0db9af470cd9478d66ad843df2542a75e537))
* **comments:** keep posted comments when an older list arrives late ([989bd1d](https://github.com/readur/readur/commit/989bd1dc99abc5ae5e39f973985245c45d06b68c))
* **comments:** offer no actions on a comment still being posted ([87fa4c3](https://github.com/readur/readur/commit/87fa4c310a92c957a3abef1750035edf723f3864))
* **comments:** stop counting a posted comment as unsaved while the list reloads ([a11d045](https://github.com/readur/readur/commit/a11d045fc201f0dc4371a3ec311aea3efe397848))
* **document:** ask before Back or a half-typed date drops unsaved edits ([6c75b54](https://github.com/readur/readur/commit/6c75b54ff98fff80fcfe4abae71cd9795426f309))
* **document:** return to the document's own place in the history ([757d027](https://github.com/readur/readur/commit/757d027426981eb2ba4bbd4f49c3d463d3d4f954))
* **documents:** lock documents in id order before a bulk delete ([4154d88](https://github.com/readur/readur/commit/4154d889ba9b1d532b7e338f015cb889a468e631))
* **documents:** lock OCR jobs before documents in a bulk delete ([5b0e1c0](https://github.com/readur/readur/commit/5b0e1c0ebc9fe8f64ee0e81270d1c7fd68b1d416))
* **i18n:** correct metadata texts and plural forms ([3f9063d](https://github.com/readur/readur/commit/3f9063d7b8d233b9357c7258715745220954a220))
* **labels:** offer editing a document's labels only once they are read ([6deee5b](https://github.com/readur/readur/commit/6deee5b7e46813c9aee036f121552993e4d494c1))
* **labels:** save a document's labels one set at a time and never before they were read ([ec41dc2](https://github.com/readur/readur/commit/ec41dc2a4f1277695db584818eb741c533dab5e8))
* **library:** forget the drawer's place when the rows change ([d3cf612](https://github.com/readur/readur/commit/d3cf612e03d19d3f65f2eaa3781c581c81cb0494))
* **library:** keep selections, damaged links and metadata filters exact ([d5779c1](https://github.com/readur/readur/commit/d5779c1c05a42e37c5021e460e34e6c42c62b71a))
* **library:** keep the drawer's place after Back, and count unused options as 0 ([9a38deb](https://github.com/readur/readur/commit/9a38debd3a1188d6de0b9941a9b23e44e2ff8097))
* **library:** keep the drawer's way back when an emptied page is replaced ([a7ca9d0](https://github.com/readur/readur/commit/a7ca9d067699ff387a493d290fe7b989fd1ab8a2))
* **library:** keep the open document's place through a failed load ([8a6b505](https://github.com/readur/readur/commit/8a6b505aece0f1346974d995805cf95528fef919))
* **library:** keep the open document's place when a save takes it out of the rows ([45dc35d](https://github.com/readur/readur/commit/45dc35d7458ac3920f4ce994393c58dcf91ae51c))
* **library:** name filters on deleted fields and show the whole bulk confirmation ([b37036d](https://github.com/readur/readur/commit/b37036d6643c31903f03fa2cf8f0afcc44d22fce))
* **library:** remember the drawer's place per page and filter ([4cc5baf](https://github.com/readur/readur/commit/4cc5baf9cf618305bcad49e1f7ce7cc6ef5efabb))
* **mcp:** declare the JSON types of a metadata value to set ([7f78c6d](https://github.com/readur/readur/commit/7f78c6d560fa56147541838a4a2deff6654549d3))
* **mcp:** let tools without arguments ignore the ones they are sent ([8421be3](https://github.com/readur/readur/commit/8421be341493331034a2acee332cd2471ff1e4fa))
* **mcp:** refuse tool arguments the tool does not have ([8f95ec1](https://github.com/readur/readur/commit/8f95ec1c71f31ba1bb046abef75e8b1434012e69))
* **mcp:** refuse unknown arguments only where filters could be misspelt ([6cea938](https://github.com/readur/readur/commit/6cea938d67d673f5a5c9ce651a8b3be554af3f5c))
* **metadata:** accept the number the form itself suggests ([8317d6a](https://github.com/readur/readur/commit/8317d6a66e2269e9834051f81c0086d1e66f364f))
* **metadata:** address PR review feedback ([e4898a4](https://github.com/readur/readur/commit/e4898a4a720afbb9890abefd6a114f05b5e2247c))
* **metadata:** correct value limits and index, add types for partial updates and filters ([050b6b6](https://github.com/readur/readur/commit/050b6b650aebc06209f60c346df36355bc41c491))
* **metadata:** find nothing when a 'not equal' value has another type than the field ([16d61f2](https://github.com/readur/readur/commit/16d61f2664b1c5a804da56e5a3e0775b93af123f))
* **metadata:** focus the visible button of an invalid select ([a986e51](https://github.com/readur/readur/commit/a986e51b462e4362e9e43d28683ca263aab1a60d))
* **metadata:** keep a cleared value of a hidden field through other saves ([602414a](https://github.com/readur/readur/commit/602414a5d5dbb451b0f6dffd0455d6d74b7c3e47))
* **metadata:** keep drafts and stored values safe in the drawer ([6df8d34](https://github.com/readur/readur/commit/6df8d3484757245af73341d37af4e8386ca4297d))
* **metadata:** keep unsaved drawer edits across tabs, label changes and failures ([a40a8b7](https://github.com/readur/readur/commit/a40a8b7b4ab33179e98bd24531072a2a8f8b3c13))
* **metadata:** let iPhones type negative amounts ([4b38891](https://github.com/readur/readur/commit/4b38891e890818519bbad28dc16f2a27caef7275))
* **metadata:** lock documents before deleting a field or label ([40d3884](https://github.com/readur/readur/commit/40d388491e94a0ee4b83a6d1bafa2edf559cbd39))
* **metadata:** make the migration repeatable like the others ([d4f31a0](https://github.com/readur/readur/commit/d4f31a0f880a59351efcbaceacabe07b5777277d))
* **metadata:** name hidden edits below an old save error and forget dates of removed fields ([c5ec0a3](https://github.com/readur/readur/commit/c5ec0a3a4826adb886aff1825ec769221a62b26f))
* **metadata:** read the saved values before the commit ([e91936b](https://github.com/readur/readur/commit/e91936b73f51c8299fbc262df760224f540556c2))
* **metadata:** refuse control characters in names and quote options for assistants ([55724e2](https://github.com/readur/readur/commit/55724e247fdba153235c9c0577cd181fb0edf9dc))
* **metadata:** refuse field names with spaces at either end ([803ffb1](https://github.com/readur/readur/commit/803ffb169297c3963d152f482c253fa264870dbc))
* **metadata:** refuse unknown field keys and state each limit once ([ec2d678](https://github.com/readur/readur/commit/ec2d67868e06268a0fedc6ddf037a6f78b915b33))
* **metadata:** show every digit of very small numbers ([da40828](https://github.com/readur/readur/commit/da40828e49906b202d35f0adf32cfd52f5031197))
* **metadata:** stop counting a kept edit that equals the stored value as unsaved ([b3af01b](https://github.com/readur/readur/commit/b3af01be512cd1a32eaaa2ce0eb48675bc258d51))
* **metadata:** suggest only numbers the form accepts ([47f718b](https://github.com/readur/readur/commit/47f718b1da3e04f3e1abfeeaaedb031e8081b75a))
* **search:** allow as many MIME types as the library's type filter sends ([2ab0f1a](https://github.com/readur/readur/commit/2ab0f1ac017566891ba75b819f582288247344ac))
* **search:** name the malformed filter in the error message ([0af6353](https://github.com/readur/readur/commit/0af6353457b0a1d7cf3a11fc5db7dce072d5a904))
* **search:** refuse oversized filter lists instead of dropping them ([2b5fd1d](https://github.com/readur/readur/commit/2b5fd1d5262576b3f7df9acc9e665743b498fd82))
* **settings:** offer a retry when labels fail to load ([d6fae5a](https://github.com/readur/readur/commit/d6fae5a896df48a49ef00c03ab730bc4f1dbbd7f))
* **settings:** point metadata search entries at their section ([0b87e4e](https://github.com/readur/readur/commit/0b87e4e8582c02064c049857d3a9a0400aaedb22))
* **settings:** protect metadata when labels and fields change ([8127bb8](https://github.com/readur/readur/commit/8127bb8b42c36d3474cdeb58b11f46d7e07e1693))
* **settings:** refresh the metadata fields when one was deleted elsewhere ([05480d1](https://github.com/readur/readur/commit/05480d1d7df7041025a07502eadbed6c76ebd161))
* **settings:** refresh the sidebar when a label was already deleted ([e48878e](https://github.com/readur/readur/commit/e48878e99060f0765e6ab7e94cca329ccf875580))
* **settings:** send only the changed properties of a metadata field ([31b35d5](https://github.com/readur/readur/commit/31b35d53155cd67d3e731789e383b9a4def9d199))
* **ui:** close a drawer that Forward reopened ([e081c7e](https://github.com/readur/readur/commit/e081c7ef5c291623df14de2eeb2943fca571f93c))
* **ui:** keep half-typed dates readable and arrow keys on select triggers ([ba411ba](https://github.com/readur/readur/commit/ba411baa3d2041b07d8c5e4ec419dcd56ead4e36))
* **ui:** keep the bulk action bar beside the sidebar ([ef44f48](https://github.com/readur/readur/commit/ef44f483ccaea3fa4f7c8fac497541c0b2f81ec1))


### Code Refactoring

* **labels:** move the name length check to a shared helper ([c27086c](https://github.com/readur/readur/commit/c27086c70f9456d1f20c40d16ac9b93294e5fe27))
* **metadata:** check names and text values in one place ([9a642d1](https://github.com/readur/readur/commit/9a642d1402c0754df9f66238e9e9e52ed8ba9268))


### Documentation

* **api:** correct the answer to uploading a file twice ([ec01872](https://github.com/readur/readur/commit/ec018720c89a7ef7dccd09a3f9087eb53ab3be6e))
* fix generated initial-admin-password path in .env.example ([#1220](https://github.com/readur/readur/issues/1220)) ([0cdbef9](https://github.com/readur/readur/commit/0cdbef9fb02b5b8918a7366c0e0de6701edff642))
* make the migration script rerunnable and correct duplicate uploads ([1400f0c](https://github.com/readur/readur/commit/1400f0ca9b4d7995ac38e3fded22a734d66309c2))
* match the guides to the finished metadata and label screens ([9ba5aeb](https://github.com/readur/readur/commit/9ba5aeb580bb36fa968a764ef29e63fd1241af8f))
* **mcp:** describe partial metadata updates and hidden label values ([e5f83ac](https://github.com/readur/readur/commit/e5f83ac358bc04cb2f5113e37050efcbfd3d7cac))
* **mcp:** say why unknown filter arguments are refused ([227a70d](https://github.com/readur/readur/commit/227a70d7017e4314d1c17ae0cb6ce746c5b5a449))
* **metadata:** document fields, filters and bulk editing ([7b141ce](https://github.com/readur/readur/commit/7b141ce25eee566ae563390c5236e7d0c29c39fe))
* name shell variables in lowercase ([f5070ed](https://github.com/readur/readur/commit/f5070ed99f4f170683ddd6ddaee8cef7d489d279))
* show upload warnings in the migration script ([da229f9](https://github.com/readur/readur/commit/da229f90f66205c1aac20f82fa79e7ad39cab15e))


### Styles

* format files touched by the metadata work ([e433e19](https://github.com/readur/readur/commit/e433e19435b4f9d1cea6c55ea353a45549566aa2))


### Tests

* **docs:** prepare the metadata examples in a function of their own ([84e703c](https://github.com/readur/readur/commit/84e703ca31635a57da96d107055eb69356574217))
* **e2e:** check the metadata settings at phone width ([fd39a90](https://github.com/readur/readur/commit/fd39a90a07c343566a2844575f45160e908ebaa1))
* **e2e:** wait for the focus before pressing Escape again ([bd71cda](https://github.com/readur/readur/commit/bd71cdac285293a3f9d839ffe85553551a548d86))
* **mcp:** follow the larger MIME type limit ([1357b8e](https://github.com/readur/readur/commit/1357b8e30410c8f8b1349428211fb2c132b89807))
* **metadata:** send a query only to the tools that have one ([1d4464a](https://github.com/readur/readur/commit/1d4464a1f4ed90801201d1896d6295061058aa5a))
* **metadata:** share the request helpers with the filter tests ([0fa2aff](https://github.com/readur/readur/commit/0fa2aff0c00fbd1acc7bbf6752723c0cf310ca9c))
* **search:** leave request fields at their defaults ([c646b96](https://github.com/readur/readur/commit/c646b96a4e5a65ad15226a278cb7be157469770a))


### Miscellaneous Chores

* **github-action:** Update action taiki-e/install-action (v2.91.5 ➔ v2.91.6) ([#1250](https://github.com/readur/readur/issues/1250)) ([70b3ddf](https://github.com/readur/readur/commit/70b3ddfa9c82efcafb3010ad1e9070fe975c1f23))
* **github-action:** Update github-actions ([#1240](https://github.com/readur/readur/issues/1240)) ([ba0f569](https://github.com/readur/readur/commit/ba0f569f90a584d0c023e5936b76c621662102d8))
* **github-action:** Update github-actions ([#1242](https://github.com/readur/readur/issues/1242)) ([e5313da](https://github.com/readur/readur/commit/e5313daa57a87f65e2ba3891537db3ffeff83923))
* **npm:** Update dependency @playwright/test (1.66.0 ➔ 1.66.1) ([#1235](https://github.com/readur/readur/issues/1235)) ([1faafa4](https://github.com/readur/readur/commit/1faafa478051577829d7f83f023085bafe290767))
* **npm:** Update dependency i18next-browser-languagedetector (8.3.1 ➔ 8.3.2) ([#1239](https://github.com/readur/readur/issues/1239)) ([a3d1392](https://github.com/readur/readur/commit/a3d1392c0dcf6dac924f718e5d060da4948ee9dd))
* **npm:** Update dependency lucide-react (1.91.0 ➔ 1.94.0) ([#1229](https://github.com/readur/readur/issues/1229)) ([83f3085](https://github.com/readur/readur/commit/83f30850c6295cc907654d7fd6811c1f6ae16f92))
* **npm:** Update dependency typescript (7.0.2 ➔ 7.1.2) ([#1236](https://github.com/readur/readur/issues/1236)) ([d6e8ec4](https://github.com/readur/readur/commit/d6e8ec43c56b05ea974fba70f07d1f4a83789c8e))
* **npm:** Update dependency vite (8.4.4 ➔ 8.4.5) ([#1246](https://github.com/readur/readur/issues/1246)) ([560d0ed](https://github.com/readur/readur/commit/560d0ed57e8de6378e000f3c7ab8d68f8b983de9))
* **rust:** Update crate dav-server (0.12.0 ➔ 0.12.1) ([#1241](https://github.com/readur/readur/issues/1241)) ([55b3e97](https://github.com/readur/readur/commit/55b3e9763f052fe169a769fc4b9fb43903fdf348))
* **rust:** Update crate libc (0.2.191 ➔ 0.2.192) ([#1243](https://github.com/readur/readur/issues/1243)) ([014b89c](https://github.com/readur/readur/commit/014b89c46458040df1c4dc925f09168a88bdda95))
* **rust:** Update crate quick-xml (0.42.0 ➔ 0.43.0) ([#1244](https://github.com/readur/readur/issues/1244)) ([6463598](https://github.com/readur/readur/commit/646359876a1fab2769183ae61636517a0840d3eb))
* **rust:** Update crate rmcp (3.15.0 ➔ 3.16.0) ([#1237](https://github.com/readur/readur/issues/1237)) ([3a26dd6](https://github.com/readur/readur/commit/3a26dd6177bd534dcbf0b6fc71045bc5bea1b40d))
* **rust:** Update crate rust_xlsxwriter (0.106.0 ➔ 0.107.0) ([#1248](https://github.com/readur/readur/issues/1248)) ([de0493c](https://github.com/readur/readur/commit/de0493cd31ea31a32aaf4afee62b3f3edb80ef41))
* **rust:** Update crate tokio (1.54.2 ➔ 1.55.0) ([#1245](https://github.com/readur/readur/issues/1245)) ([69df490](https://github.com/readur/readur/commit/69df4901ff149bd4be6583d2fb9380435e55562d))
* **rust:** Update crate zip (9.9.0 ➔ 9.10.0) ([#1238](https://github.com/readur/readur/issues/1238)) ([945af2b](https://github.com/readur/readur/commit/945af2bf7e1e49f4dfa49ee6770a639fe3b48d98))

## [3.1.7](https://github.com/readur/readur/compare/v3.1.6...v3.1.7) (2026-12-20)


### Miscellaneous Chores

* **github-action:** Update action taiki-e/install-action (v2.90.18 ➔ v2.90.19) ([#1209](https://github.com/readur/readur/issues/1209)) ([ff700e4](https://github.com/readur/readur/commit/ff700e43002c6d92d9d400744335b021e204a16f))
* **github-action:** Update action taiki-e/install-action (v2.90.19 ➔ v2.91.0) ([#1214](https://github.com/readur/readur/issues/1214)) ([3b0b820](https://github.com/readur/readur/commit/3b0b8209638e0229639747ef64f719d0d0b42561))
* **github-action:** Update action taiki-e/install-action (v2.91.0 ➔ v2.91.1) ([#1217](https://github.com/readur/readur/issues/1217)) ([5efab7d](https://github.com/readur/readur/commit/5efab7d8cbfa9901625dbf9876eec9cf1a863ff5))
* **github-action:** Update action taiki-e/install-action (v2.91.2 ➔ v2.91.3) ([#1231](https://github.com/readur/readur/issues/1231)) ([ba4c7f7](https://github.com/readur/readur/commit/ba4c7f71605330dddc46cabca0bcb0f4e4fbff8c))
* **github-action:** Update github-actions ([#1205](https://github.com/readur/readur/issues/1205)) ([9881add](https://github.com/readur/readur/commit/9881addd3c9e39ba8c3b9f42f5498fe00b833994))
* **mise:** Update tool lefthook (2.3.2 ➔ 2.3.3) ([#1222](https://github.com/readur/readur/issues/1222)) ([05fd01c](https://github.com/readur/readur/commit/05fd01c6179fe50a95eac029f6ebdc53dbd656c0))
* **mise:** Update tool node (26.15.0 ➔ v26.15.1) ([#1233](https://github.com/readur/readur/issues/1233)) ([d7770b7](https://github.com/readur/readur/commit/d7770b7d876f68bd20cb9f2e44a04acd9302e5a5))
* **npm:** Update dependency @playwright/test (1.65.2 ➔ 1.66.0) ([#1211](https://github.com/readur/readur/issues/1211)) ([a5535db](https://github.com/readur/readur/commit/a5535db645418af602bba094a791de2a3e4f25e3))
* **npm:** Update dependency @testing-library/user-event (14.6.14 ➔ 14.6.15) ([#1207](https://github.com/readur/readur/issues/1207)) ([42c797b](https://github.com/readur/readur/commit/42c797bf7797c55803369bd8f5159015318f96dc))
* **npm:** Update dependency @types/node (26.6.11 ➔ 26.6.12) ([#1208](https://github.com/readur/readur/issues/1208)) ([e463125](https://github.com/readur/readur/commit/e4631255d14047e5da12691d8b0b0862ac8d329a))
* **npm:** Update dependency @types/react (19.3.3 ➔ 19.3.4) ([#1223](https://github.com/readur/readur/issues/1223)) ([3d685c7](https://github.com/readur/readur/commit/3d685c7eec63b7025331edd1d44254d682d13561))
* **npm:** Update dependency i18next-http-backend (4.1.2 ➔ 4.1.3) ([#1213](https://github.com/readur/readur/issues/1213)) ([581c80a](https://github.com/readur/readur/commit/581c80a90cf19116f4efb02c8efee06ee85dc486))
* **npm:** Update dependency lucide-react (1.89.0 ➔ 1.90.0) ([#1212](https://github.com/readur/readur/issues/1212)) ([d90b252](https://github.com/readur/readur/commit/d90b252e50804b13ab902719660dc57abcd37576))
* **npm:** Update dependency lucide-react (1.90.0 ➔ 1.91.0) ([#1216](https://github.com/readur/readur/issues/1216)) ([2806b8d](https://github.com/readur/readur/commit/2806b8dc3da2e62bc3a57e6be19421592e1a83d9))
* **npm:** Update dependency react-dropzone (20.2.1 ➔ 20.2.2) ([#1218](https://github.com/readur/readur/issues/1218)) ([cfbf4aa](https://github.com/readur/readur/commit/cfbf4aaf4d5e74d591953e7abf4a774c517257da))
* **npm:** Update dependency react-dropzone (20.2.2 ➔ 20.2.3) ([#1224](https://github.com/readur/readur/issues/1224)) ([488aabb](https://github.com/readur/readur/commit/488aabb8cfeb7d4abc0c23446ee4b5122bc27eed))
* **npm:** Update dependency react-router-dom (7.18.7 ➔ 7.18.8) ([#1232](https://github.com/readur/readur/issues/1232)) ([56080a6](https://github.com/readur/readur/commit/56080a621f41a3c9df4e9f4ca1716de48444b6ee))
* **npm:** Update dependency vite (8.4.1 ➔ 8.4.3) ([#1197](https://github.com/readur/readur/issues/1197)) ([251f2f5](https://github.com/readur/readur/commit/251f2f5db45c04d94a61fcbd2875735a3c653de5))
* **npm:** Update dependency vite (8.4.3 ➔ 8.4.4) ([#1228](https://github.com/readur/readur/issues/1228)) ([4274675](https://github.com/readur/readur/commit/42746756694eb44933290324b7fc15bae7b4c24e))
* **rust:** Update crate hyper-util (0.1.21 ➔ 0.1.22) ([#1206](https://github.com/readur/readur/issues/1206)) ([89ce47a](https://github.com/readur/readur/commit/89ce47a71be4debb38b06245054bd4486bbd9761))
* **rust:** Update crate rmcp (3.12.1 ➔ 3.13.0) ([#1203](https://github.com/readur/readur/issues/1203)) ([ec408ab](https://github.com/readur/readur/commit/ec408abf0b55907f27e68b3bb6b52ab1070c80dc))
* **rust:** Update crate rmcp (3.13.0 ➔ 3.14.0) ([#1226](https://github.com/readur/readur/issues/1226)) ([66b85c2](https://github.com/readur/readur/commit/66b85c277a641aea22efc917b92e8b3fe959fdcf))
* **rust:** Update crate rmcp (3.14.0 ➔ 3.15.0) ([#1230](https://github.com/readur/readur/issues/1230)) ([03e559a](https://github.com/readur/readur/commit/03e559ab2c09c47ed70d35cdbca5e399626aef8a))
* **rust:** Update crate rust_xlsxwriter (0.105.0 ➔ 0.106.0) ([#1219](https://github.com/readur/readur/issues/1219)) ([45d427c](https://github.com/readur/readur/commit/45d427c2cb7c0971ce9df2f27ff2530c9a49741a))
* **rust:** Update crate tokio (1.54.1 ➔ 1.54.2) ([#1215](https://github.com/readur/readur/issues/1215)) ([627fd9b](https://github.com/readur/readur/commit/627fd9ba08108ea8e5cbef402ccfa822c0679b67))
* **rust:** Update github-actions ([#1221](https://github.com/readur/readur/issues/1221)) ([f4a5431](https://github.com/readur/readur/commit/f4a543197659a77a82ab05aa319ec0d0e5eff6a6))
* **rust:** Update testcontainers ([#1012](https://github.com/readur/readur/issues/1012)) ([37d6f74](https://github.com/readur/readur/commit/37d6f74c640b6c5e806f6ab864138761341326a1))

## [3.1.6](https://github.com/readur/readur/compare/v3.1.5...v3.1.6) (2026-12-12)


### Bug Fixes

* **security:** enforce client-side validation rules on the server ([#1193](https://github.com/readur/readur/issues/1193)) ([51c137e](https://github.com/readur/readur/commit/51c137e8df1ecdc635d45bd09852bc57568e1825))


### Miscellaneous Chores

* **container:** Update image alpine (3.24 ➔ 3.25) ([#1179](https://github.com/readur/readur/issues/1179)) ([df89959](https://github.com/readur/readur/commit/df899599eb26957730a0aacc036bec7d4538497a))
* **deps:** Update dependency ocrmypdf (17.14.2 ➔ 17.15.0) ([#1181](https://github.com/readur/readur/issues/1181)) ([1bcb6b4](https://github.com/readur/readur/commit/1bcb6b49fb106195c8e747918b087c77a5d544ac))
* **deps:** Update dependency ocrmypdf (17.15.0 ➔ 17.15.1) ([#1185](https://github.com/readur/readur/issues/1185)) ([77a2b26](https://github.com/readur/readur/commit/77a2b260cedf52b820a0060c61e1737860ef7f44))
* **github-action:** Update action actions/setup-node (v7.1.0 ➔ v7.2.0) ([#1170](https://github.com/readur/readur/issues/1170)) ([c022141](https://github.com/readur/readur/commit/c022141b92cdea09b3430ad629970e2b6eb625b0))
* **github-action:** Update action github/codeql-action (v4.39.4 ➔ v4.39.5) ([#1131](https://github.com/readur/readur/issues/1131)) ([862829e](https://github.com/readur/readur/commit/862829efc0a444f2e77452ba4f6915ec368ce020))
* **github-action:** Update action github/codeql-action (v4.39.5 ➔ v4.39.6) ([#1201](https://github.com/readur/readur/issues/1201)) ([63b492d](https://github.com/readur/readur/commit/63b492d9eb20db6a4e11b80d38b62194bc587f88))
* **github-action:** Update action jdx/mise-action (v5.3.0 ➔ v5.4.0) ([#1156](https://github.com/readur/readur/issues/1156)) ([b6806d7](https://github.com/readur/readur/commit/b6806d7f68a9764c212c761d69f457156efaa7f8))
* **github-action:** Update action jdx/mise-action (v5.5.0 ➔ v5.6.0) ([#1196](https://github.com/readur/readur/issues/1196)) ([983aefb](https://github.com/readur/readur/commit/983aefb1fcebcea706cc4d79cd66e47f05af3acc))
* **github-action:** Update action taiki-e/install-action (v2.90.10 ➔ v2.90.11) ([#1150](https://github.com/readur/readur/issues/1150)) ([4b62f74](https://github.com/readur/readur/commit/4b62f74cadcbe041252c70cdb7a39a99c0dfc04a))
* **github-action:** Update action taiki-e/install-action (v2.90.12 ➔ v2.90.13) ([#1178](https://github.com/readur/readur/issues/1178)) ([7ad42cf](https://github.com/readur/readur/commit/7ad42cff900f3d30b45b86f5735a1a1b3874905b))
* **github-action:** Update action taiki-e/install-action (v2.90.14 ➔ v2.90.15) ([#1186](https://github.com/readur/readur/issues/1186)) ([b14f368](https://github.com/readur/readur/commit/b14f36852255baec112de1fd1076692d08c53a6a))
* **github-action:** Update action taiki-e/install-action (v2.90.8 ➔ v2.90.10) ([#1143](https://github.com/readur/readur/issues/1143)) ([72383fe](https://github.com/readur/readur/commit/72383fe8a14ef83749a8f5ddf4e0ff6f28783152))
* **github-action:** Update github-actions ([#1166](https://github.com/readur/readur/issues/1166)) ([a3b67c5](https://github.com/readur/readur/commit/a3b67c567746b13f02123ea2ddca2d37312b65d3))
* **github-action:** Update github-actions ([#1187](https://github.com/readur/readur/issues/1187)) ([545c1bb](https://github.com/readur/readur/commit/545c1bbb046ff12f9ea5a4429114cce7a08e0cfb))
* **github-action:** Update github-actions ([#1199](https://github.com/readur/readur/issues/1199)) ([41c5014](https://github.com/readur/readur/commit/41c5014c588a1cb3a961c4706229e7b8e0619154))
* **helm:** Update chart common (5.3.0 ➔ 5.4.0) ([#1202](https://github.com/readur/readur/issues/1202)) ([765d7e3](https://github.com/readur/readur/commit/765d7e3785b6bcf097c310bed668dfb0fee6acd7))
* **mise:** Update tool lefthook (2.2.2 ➔ 2.2.3) ([#1132](https://github.com/readur/readur/issues/1132)) ([c384feb](https://github.com/readur/readur/commit/c384feb16adf20b63fa44a3feb484384578ff4f5))
* **mise:** Update tool lefthook (2.2.3 ➔ 2.2.4) ([#1147](https://github.com/readur/readur/issues/1147)) ([f90cd35](https://github.com/readur/readur/commit/f90cd35d380af90c4a0ff1d312aba9e9579e5dff))
* **mise:** Update tool lefthook (2.2.4 ➔ 2.3.1) ([#1182](https://github.com/readur/readur/issues/1182)) ([9344a04](https://github.com/readur/readur/commit/9344a04216ca2757014c6f95ed39d3ad1cd16f2a))
* **mise:** Update tool lefthook (2.3.1 ➔ 2.3.2) ([#1194](https://github.com/readur/readur/issues/1194)) ([1e06690](https://github.com/readur/readur/commit/1e06690a37a68e7387efdf5bcb2b71eb79bba72e))
* **mise:** Update tool node (26.13.1 ➔ v26.14.0) ([#1160](https://github.com/readur/readur/issues/1160)) ([1f6fcf3](https://github.com/readur/readur/commit/1f6fcf3bc8d1bb390aef16e0a613a5d56b78139f))
* **mise:** Update tool node (26.14.0 ➔ v26.15.0) ([#1191](https://github.com/readur/readur/issues/1191)) ([842d882](https://github.com/readur/readur/commit/842d8826f37f731cda9b066ee8129843323c4149))
* **mise:** Update tool rust (1.100.0 ➔ 1.100.1) ([#1152](https://github.com/readur/readur/issues/1152)) ([b3dbe31](https://github.com/readur/readur/commit/b3dbe31fbe0d16eb19ce8ee5362e748e2938c728))
* **mise:** Update tool shellcheck (0.11.0 ➔ 0.12.0) ([#1176](https://github.com/readur/readur/issues/1176)) ([381f021](https://github.com/readur/readur/commit/381f021a200ac99417080e08f682dc0d30d14513))
* **npm:** Update dependency @playwright/test (1.65.1 ➔ 1.65.2) ([#1165](https://github.com/readur/readur/issues/1165)) ([359fe32](https://github.com/readur/readur/commit/359fe324baa3e42ab79b5ac6e9bb3f188796a1c4))
* **npm:** Update dependency @testing-library/user-event (14.6.13 ➔ 14.6.14) ([#1168](https://github.com/readur/readur/issues/1168)) ([b021693](https://github.com/readur/readur/commit/b02169326911382cf211b16b5dd0f661f0e8b199))
* **npm:** Update dependency @types/node (26.6.10 ➔ 26.6.11) ([#1145](https://github.com/readur/readur/issues/1145)) ([72f5963](https://github.com/readur/readur/commit/72f5963429ea64a5f8c52ed3d11f7562e1e81c07))
* **npm:** Update dependency @types/node (26.6.6 ➔ 26.6.7) ([#1136](https://github.com/readur/readur/issues/1136)) ([e0ab9f0](https://github.com/readur/readur/commit/e0ab9f0a43c10cd9efc2337dd5f642a872b36222))
* **npm:** Update dependency @types/node (26.6.7 ➔ 26.6.10) ([#1139](https://github.com/readur/readur/issues/1139)) ([77ff956](https://github.com/readur/readur/commit/77ff95677066c8f10f921b2c55e930b425ed34a9))
* **npm:** Update dependency @types/react (19.3.0 ➔ 19.3.3) ([#1137](https://github.com/readur/readur/issues/1137)) ([aab95e7](https://github.com/readur/readur/commit/aab95e7a7480efabf8a90d8e41738e4c88d0d14b))
* **npm:** Update dependency @vitejs/plugin-react (6.3.0 ➔ 6.3.1) ([#1171](https://github.com/readur/readur/issues/1171)) ([b0e045c](https://github.com/readur/readur/commit/b0e045c903d0c75bbd05f6676b2a677050f7cbd5))
* **npm:** Update dependency axios (1.21.1 ➔ 1.22.0) ([#1174](https://github.com/readur/readur/issues/1174)) ([b251fa0](https://github.com/readur/readur/commit/b251fa0682e790584ed80507a4e959f46a76f936))
* **npm:** Update dependency i18next-http-backend (4.1.1 ➔ 4.1.2) ([#1140](https://github.com/readur/readur/issues/1140)) ([0accc1e](https://github.com/readur/readur/commit/0accc1e70649f181915408291e0fbd5d183c1da1))
* **npm:** Update dependency lucide-react (1.79.0 ➔ 1.80.0) ([#1141](https://github.com/readur/readur/issues/1141)) ([1729159](https://github.com/readur/readur/commit/1729159b8d8a86bca78559577f62f62cd7610e03))
* **npm:** Update dependency lucide-react (1.80.0 ➔ 1.81.0) ([#1148](https://github.com/readur/readur/issues/1148)) ([1922fad](https://github.com/readur/readur/commit/1922fadec8a92d61f7468e983cfb063b16fb0dee))
* **npm:** Update dependency lucide-react (1.81.0 ➔ 1.82.0) ([#1153](https://github.com/readur/readur/issues/1153)) ([7103ec1](https://github.com/readur/readur/commit/7103ec1fa25a3512a1679e6b2cf0e01c02414f50))
* **npm:** Update dependency lucide-react (1.82.0 ➔ 1.83.0) ([#1155](https://github.com/readur/readur/issues/1155)) ([eb0228e](https://github.com/readur/readur/commit/eb0228ee99f610e500f8ce2d4b1575efc04d429d))
* **npm:** Update dependency lucide-react (1.83.0 ➔ 1.84.0) ([#1158](https://github.com/readur/readur/issues/1158)) ([22a62ae](https://github.com/readur/readur/commit/22a62ae364a281baeada6a073d533d73e32aa0d7))
* **npm:** Update dependency lucide-react (1.84.0 ➔ 1.85.0) ([#1164](https://github.com/readur/readur/issues/1164)) ([70a95cf](https://github.com/readur/readur/commit/70a95cfa1af48e8551a0b5246b55a5e95c01a00c))
* **npm:** Update dependency lucide-react (1.85.0 ➔ 1.86.0) ([#1172](https://github.com/readur/readur/issues/1172)) ([b1c3ee6](https://github.com/readur/readur/commit/b1c3ee6f298a6fe0646b361bc3cedb1b8defc453))
* **npm:** Update dependency lucide-react (1.86.0 ➔ 1.87.0) ([#1177](https://github.com/readur/readur/issues/1177)) ([d657103](https://github.com/readur/readur/commit/d65710392c650a00d526cc5eb1891ec39ad2dbe6))
* **npm:** Update dependency lucide-react (1.87.0 ➔ 1.88.0) ([#1183](https://github.com/readur/readur/issues/1183)) ([3ee96be](https://github.com/readur/readur/commit/3ee96bea246787ad7d0fff3e8c29d3cbe4f05bb0))
* **npm:** Update dependency lucide-react (1.88.0 ➔ 1.89.0) ([#1198](https://github.com/readur/readur/issues/1198)) ([8fa03f8](https://github.com/readur/readur/commit/8fa03f8e741b38615f5339d8d70229b05e1508e3))
* **npm:** Update dependency react-aria-components (1.22.1 ➔ 1.23.0) ([#1175](https://github.com/readur/readur/issues/1175)) ([d94ad2b](https://github.com/readur/readur/commit/d94ad2b0c1c826690f4b66d84927d5763469bea8))
* **npm:** Update dependency react-router-dom (7.18.6 ➔ 7.18.7) ([#1134](https://github.com/readur/readur/issues/1134)) ([efcb2ba](https://github.com/readur/readur/commit/efcb2baf27357e9e4d28756d2f260b21a3fe6895))
* **npm:** Update dependency vite (8.3.8 ➔ 8.4.0) ([#1149](https://github.com/readur/readur/issues/1149)) ([2ba78a2](https://github.com/readur/readur/commit/2ba78a20b9478f51ae4a1ec68677907fb8f39d19))
* **npm:** Update dependency vite (8.4.0 ➔ 8.4.1) ([#1169](https://github.com/readur/readur/issues/1169)) ([38512d1](https://github.com/readur/readur/commit/38512d1337b1d868b75dd233ea3070ee24c27c48))
* **npm:** Update fontsource monorepo (5.3.0 ➔ 5.3.1) ([#1188](https://github.com/readur/readur/issues/1188)) ([c972178](https://github.com/readur/readur/commit/c972178f4038ef0bede0e0694c91446b43667c16))
* **npm:** Update vitest monorepo (5.1.1 ➔ 5.1.2) ([#1142](https://github.com/readur/readur/issues/1142)) ([2fabaf4](https://github.com/readur/readur/commit/2fabaf4592e1ba97671a8e6a849df042a3aafc80))
* **rust:** Update aws-sdk-rust monorepo ([#1146](https://github.com/readur/readur/issues/1146)) ([201117b](https://github.com/readur/readur/commit/201117b9348840dd4a99524094183ab83cc69a9e))
* **rust:** Update crate aws-sdk-s3 (1.162.0 ➔ 1.163.0) ([#1159](https://github.com/readur/readur/issues/1159)) ([2fc960d](https://github.com/readur/readur/commit/2fc960d46fa09e9387501c403594967852be4e56))
* **rust:** Update crate aws-smithy-runtime-api (1.22.0 ➔ 1.22.1) ([#1135](https://github.com/readur/readur/issues/1135)) ([60f7a67](https://github.com/readur/readur/commit/60f7a67d8d0202a02df4c6b3823277e751916277))
* **rust:** Update crate clap (4.6.9 ➔ 4.6.10) ([#1138](https://github.com/readur/readur/issues/1138)) ([4547984](https://github.com/readur/readur/commit/45479843e50364cc2bd40b5b2db9ea8100728fdf))
* **rust:** Update crate http (1.5.0 ➔ 1.6.0) ([#1167](https://github.com/readur/readur/issues/1167)) ([fca5c28](https://github.com/readur/readur/commit/fca5c28b98123330b1fcce6a1994ad15088f863a))
* **rust:** Update crate hyper (1.13.0 ➔ 1.13.1) ([#1195](https://github.com/readur/readur/issues/1195)) ([1fbedba](https://github.com/readur/readur/commit/1fbedbafedb4a21c96508b5d8817105611f8e4b1))
* **rust:** Update crate ipnet (2.12.2 ➔ 2.12.3) ([#1157](https://github.com/readur/readur/issues/1157)) ([7815a26](https://github.com/readur/readur/commit/7815a268ead22c64cd87165c19697642c058aca4))
* **rust:** Update crate rand (0.10.3 ➔ 0.10.5) ([#1080](https://github.com/readur/readur/issues/1080)) ([f1add4f](https://github.com/readur/readur/commit/f1add4fd8ccaa76883687f8ec8f1c1c0acd7b1ec))
* **rust:** Update crate rmcp (3.11.0 ➔ 3.12.0) ([#1151](https://github.com/readur/readur/issues/1151)) ([b4d4bc0](https://github.com/readur/readur/commit/b4d4bc08a84c8c85681221de7bc80c0546878eac))
* **rust:** Update crate rmcp (3.12.0 ➔ 3.12.1) ([#1173](https://github.com/readur/readur/issues/1173)) ([72fa075](https://github.com/readur/readur/commit/72fa07560b7d5eb16b2d0365f88c6249fd6c384f))
* **rust:** Update crate rust_xlsxwriter (0.104.0 ➔ 0.105.0) ([#1161](https://github.com/readur/readur/issues/1161)) ([3ef6a91](https://github.com/readur/readur/commit/3ef6a91a9db3fbead3fd2b6e8cf617f1269edc06))
* **rust:** Update crate serde_json (1.0.154 ➔ 1.0.157) ([#1189](https://github.com/readur/readur/issues/1189)) ([61f641e](https://github.com/readur/readur/commit/61f641e99223c778700646a87826836f1b0f3d25))
* **rust:** Update crate sha2 (0.11.1 ➔ 0.11.2) ([#1144](https://github.com/readur/readur/issues/1144)) ([2cada77](https://github.com/readur/readur/commit/2cada770a8e16896fd6b53a905de823893e4eea8))
* **rust:** Update crate sha2 (0.11.2 ➔ 0.11.3) ([#1162](https://github.com/readur/readur/issues/1162)) ([07e0037](https://github.com/readur/readur/commit/07e0037babca33e7664ca4931cb5f642941eab1c))
* **rust:** Update crate sysinfo (0.40.4 ➔ 0.40.5) ([#1163](https://github.com/readur/readur/issues/1163)) ([d414885](https://github.com/readur/readur/commit/d41488553aad2deb00e8592f23ca2deaeb47a9d6))
* **rust:** Update crate zip (9.8.2 ➔ 9.9.0) ([#1154](https://github.com/readur/readur/issues/1154)) ([12c5239](https://github.com/readur/readur/commit/12c5239e99915cb8f7e30cf120f3049e2d3857b4))
* **rust:** Update github-actions ([#1180](https://github.com/readur/readur/issues/1180)) ([7bf83d2](https://github.com/readur/readur/commit/7bf83d246f83bb44b79f504f5e4b0b56017e53db))

## [3.1.5](https://github.com/readur/readur/compare/v3.1.4...v3.1.5) (2026-11-27)


### Miscellaneous Chores

* **github-action:** Update action github/codeql-action (v4.39.3 ➔ v4.39.4) ([#1116](https://github.com/readur/readur/issues/1116)) ([6c98264](https://github.com/readur/readur/commit/6c98264febacbd23735cfaade6ab21687955f029))
* **github-action:** Update action int128/diff-action (v2.43.0 ➔ v2.44.0) ([#1123](https://github.com/readur/readur/issues/1123)) ([ff2c859](https://github.com/readur/readur/commit/ff2c8592969e972baa212f1b579d020c8f8b687e))
* **github-action:** Update action taiki-e/install-action (v2.87.32 ➔ v2.90.6) ([#1112](https://github.com/readur/readur/issues/1112)) ([58f535b](https://github.com/readur/readur/commit/58f535b93d2e5edd122f95a29213bfcb804dd496))
* **github-action:** Update github-actions ([#1121](https://github.com/readur/readur/issues/1121)) ([286f859](https://github.com/readur/readur/commit/286f85987eed0e4c29e3cb66010b710bf1e64606))
* **mise:** Update tool aqua:zizmorcore/zizmor (1.32.0 ➔ 1.33.1) ([#1124](https://github.com/readur/readur/issues/1124)) ([f04cb56](https://github.com/readur/readur/commit/f04cb565960c97cc051ec09609525c4f69dfbd4c))
* **npm:** Update dependency i18next-http-backend (4.1.0 ➔ 4.1.1) ([#1122](https://github.com/readur/readur/issues/1122)) ([c984535](https://github.com/readur/readur/commit/c984535019c0040e84b01925c99175592843efa1))
* **npm:** Update dependency lucide-react (1.76.0 ➔ 1.77.0) ([#1118](https://github.com/readur/readur/issues/1118)) ([2a837d9](https://github.com/readur/readur/commit/2a837d93ded43d1dde8f36adf8b46af14c4d43bb))
* **npm:** Update dependency lucide-react (1.77.0 ➔ 1.78.0) ([#1128](https://github.com/readur/readur/issues/1128)) ([0b5a359](https://github.com/readur/readur/commit/0b5a3591fd9058dca80200cafe0b5374fa3615d2))
* **npm:** Update dependency lucide-react (1.78.0 ➔ 1.79.0) ([#1130](https://github.com/readur/readur/issues/1130)) ([14a3f96](https://github.com/readur/readur/commit/14a3f9674fc94f96c5e744c00c53d0fa678e9487))
* **rust:** Update crate anyhow (1.0.104 ➔ 1.0.105) ([#1126](https://github.com/readur/readur/issues/1126)) ([86c90ad](https://github.com/readur/readur/commit/86c90ad805c803a891e177de3ffe1f5f4a84baf1))
* **rust:** Update crate clap (4.6.8 ➔ 4.6.9) ([#1114](https://github.com/readur/readur/issues/1114)) ([7b5fbb2](https://github.com/readur/readur/commit/7b5fbb255da0e6af2c6e9ebc814c7634017176dd))
* **rust:** Update crate hyper (1.12.0 ➔ 1.13.0) ([#1129](https://github.com/readur/readur/issues/1129)) ([762e1be](https://github.com/readur/readur/commit/762e1be3b5359178b7664a381cefb14ea0882020))
* **rust:** Update crate rust_xlsxwriter (0.103.0 ➔ 0.104.0) ([#1125](https://github.com/readur/readur/issues/1125)) ([508a660](https://github.com/readur/readur/commit/508a6606ac1750a046af564c6f2b2fa3dffb3317))
* **rust:** Update crate schemars (1.2.2 ➔ 1.2.3) ([#1111](https://github.com/readur/readur/issues/1111)) ([2d952e9](https://github.com/readur/readur/commit/2d952e9e49601dea4971da4d0f0ec32c2e3bc937))
* **rust:** Update crate url (2.5.8 ➔ 2.5.9) ([#1119](https://github.com/readur/readur/issues/1119)) ([106a4b8](https://github.com/readur/readur/commit/106a4b887ec5ff57f48da10b0eeab9c752b6fd43))
* **rust:** Update crate walkdir (2.5.0 ➔ 2.5.1) ([#1120](https://github.com/readur/readur/issues/1120)) ([43647f0](https://github.com/readur/readur/commit/43647f046760d12f0e2916548bb83ec26b5b709e))
* **rust:** Update crate zip (9.7.3 ➔ 9.8.0) ([#1115](https://github.com/readur/readur/issues/1115)) ([9abe15b](https://github.com/readur/readur/commit/9abe15bf4f7358c472793ee0dac761999313ace4))
* **rust:** Update crate zip (9.8.0 ➔ 9.8.1) ([#1117](https://github.com/readur/readur/issues/1117)) ([b8095fb](https://github.com/readur/readur/commit/b8095fb5ee8f62fb1d6aa2100c42943564e4ecb8))
* **rust:** Update crate zip (9.8.1 ➔ 9.8.2) ([#1127](https://github.com/readur/readur/issues/1127)) ([24bf0b1](https://github.com/readur/readur/commit/24bf0b17c321a47fc8daea3d0b02ba7534219cbc))

## [3.1.4](https://github.com/readur/readur/compare/v3.1.3...v3.1.4) (2026-11-22)


### Miscellaneous Chores

* **config:** migrate config .renovaterc.json5 ([#1073](https://github.com/readur/readur/issues/1073)) ([c02e2be](https://github.com/readur/readur/commit/c02e2bee62e7777280c1d7844f453edb81e495ce))
* **container:** Update image rust (1.99 ➔ 1.100) ([#1071](https://github.com/readur/readur/issues/1071)) ([7ca3748](https://github.com/readur/readur/commit/7ca37488b4eb9f4c8cdb9e81b93b32db20590543))
* **deps:** Update dependency ocrmypdf (17.14.1 ➔ 17.14.2) ([#1081](https://github.com/readur/readur/issues/1081)) ([f167656](https://github.com/readur/readur/commit/f1676562deb8546ee1d0f46df97f4d7044733f7d))
* **github-action:** Update action alpine/helm (4.3.1 ➔ 4.3.2) ([#1072](https://github.com/readur/readur/issues/1072)) ([b4a20b8](https://github.com/readur/readur/commit/b4a20b8ac64c73d9fad41f2f6783e400a4eb6b4d))
* **github-action:** Update action jdx/mise-action (v5.2.7 ➔ v5.2.8) ([#1069](https://github.com/readur/readur/issues/1069)) ([1473865](https://github.com/readur/readur/commit/147386593d522bfe0dc59f3fc79a668834010eae))
* **github-action:** Update action jdx/mise-action (v5.2.8 ➔ v5.2.9) ([#1079](https://github.com/readur/readur/issues/1079)) ([0c0f98c](https://github.com/readur/readur/commit/0c0f98cba8896f0034d0508e910b737fab6010a5))
* **github-action:** Update github-actions ([#1102](https://github.com/readur/readur/issues/1102)) ([891fbf7](https://github.com/readur/readur/commit/891fbf7578f796bc898997d5cf34c7f40aa0b415))
* **npm:** Update dependency @playwright/test (1.65.0 ➔ 1.65.1) ([#1075](https://github.com/readur/readur/issues/1075)) ([5600fd1](https://github.com/readur/readur/commit/5600fd11d34c178d033889d9bd1ac1bb0fe6aabb))
* **npm:** Update dependency @testing-library/user-event (14.6.10 ➔ 14.6.12) ([#1082](https://github.com/readur/readur/issues/1082)) ([90d98a8](https://github.com/readur/readur/commit/90d98a83a0fe1744e695a61754d7547edaa7aa1f))
* **npm:** Update dependency @testing-library/user-event (14.6.12 ➔ 14.6.13) ([#1105](https://github.com/readur/readur/issues/1105)) ([cbbf75d](https://github.com/readur/readur/commit/cbbf75dd693b19ca64dba04958567c5566d246d7))
* **npm:** Update dependency i18next-browser-languagedetector (8.3.0 ➔ 8.3.1) ([#1092](https://github.com/readur/readur/issues/1092)) ([37993c1](https://github.com/readur/readur/commit/37993c1b57e60cf2a362dc5210e9b6566dfd26a6))
* **npm:** Update dependency i18next-http-backend (4.0.10 ➔ 4.1.0) ([#1103](https://github.com/readur/readur/issues/1103)) ([c208abe](https://github.com/readur/readur/commit/c208abec43fecc9d6593e4ffa7fe5a309fa891ae))
* **npm:** Update dependency lucide-react (1.72.0 ➔ 1.73.0) ([#1076](https://github.com/readur/readur/issues/1076)) ([2e6dead](https://github.com/readur/readur/commit/2e6dead4a5cdbf69fa8ef8ac70ae97e582c38f14))
* **npm:** Update dependency lucide-react (1.73.0 ➔ 1.74.0) ([#1091](https://github.com/readur/readur/issues/1091)) ([dfd83b5](https://github.com/readur/readur/commit/dfd83b5be9cf4064c83d8975f2a91ea8031c8d50))
* **npm:** Update dependency lucide-react (1.74.0 ➔ 1.75.0) ([#1098](https://github.com/readur/readur/issues/1098)) ([4863a57](https://github.com/readur/readur/commit/4863a5705260ded8c5befd2c11b76454d047d433))
* **npm:** Update dependency lucide-react (1.75.0 ➔ 1.76.0) ([#1110](https://github.com/readur/readur/issues/1110)) ([a2689fa](https://github.com/readur/readur/commit/a2689fa197f4f46157b603512e589e1cb63e22b0))
* **npm:** Update dependency react-dropzone (20.2.0 ➔ 20.2.1) ([#1106](https://github.com/readur/readur/issues/1106)) ([25e3310](https://github.com/readur/readur/commit/25e3310c7cce01714845b7db2e2e3f1987e2d0b8))
* **npm:** Update dependency react-router-dom (7.18.5 ➔ 7.18.6) ([#1101](https://github.com/readur/readur/issues/1101)) ([08977e4](https://github.com/readur/readur/commit/08977e487133cf9741b3febd914073197f4d88bb))
* **npm:** Update vitest monorepo (5.1.0 ➔ 5.1.1) ([#1100](https://github.com/readur/readur/issues/1100)) ([cc5408d](https://github.com/readur/readur/commit/cc5408d54a6894f72155c9a2460b30261776977c))
* **renovate-config:** Update config home-operations/renovate-presets (11.0.0 ➔ 12.0.0) ([#1077](https://github.com/readur/readur/issues/1077)) ([24f780f](https://github.com/readur/readur/commit/24f780f13b4f0d19fd903c990e5d5457325545ea))
* **rust:** Update aws-sdk-rust monorepo ([#1084](https://github.com/readur/readur/issues/1084)) ([233b414](https://github.com/readur/readur/commit/233b414a71fdf71f4317a5a1f47fbfa9948718ba))
* **rust:** Update aws-sdk-rust monorepo ([#1093](https://github.com/readur/readur/issues/1093)) ([3612e67](https://github.com/readur/readur/commit/3612e676416fa85a3c98d0912734e905a114c559))
* **rust:** Update crate aws-sdk-s3 (1.160.0 ➔ 1.161.0) ([#1104](https://github.com/readur/readur/issues/1104)) ([3a917b0](https://github.com/readur/readur/commit/3a917b099053e9692ad7ebbe08019f13b17a210d))
* **rust:** Update crate bytes (1.12.1 ➔ 1.12.2) ([#1094](https://github.com/readur/readur/issues/1094)) ([ecaaa1f](https://github.com/readur/readur/commit/ecaaa1f446bc4e1b45a6a53763237f929f6a8c5e))
* **rust:** Update crate clap (4.6.7 ➔ 4.6.8) ([#1085](https://github.com/readur/readur/issues/1085)) ([bda48dd](https://github.com/readur/readur/commit/bda48dd8fe8add091e2be9d7270a7d71e441d2f7))
* **rust:** Update crate regex (1.13.1 ➔ 1.13.2) ([#1097](https://github.com/readur/readur/issues/1097)) ([8ddd6e1](https://github.com/readur/readur/commit/8ddd6e18004ab8945c1ab4618553a093461f51b6))
* **rust:** Update crate rust_xlsxwriter (0.102.0 ➔ 0.103.0) ([#1108](https://github.com/readur/readur/issues/1108)) ([23d74d5](https://github.com/readur/readur/commit/23d74d55e99a98a83de6f876be45d395cc7b05d0))
* **rust:** Update crate sqlx (0.9.0 ➔ 0.9.1) ([#1095](https://github.com/readur/readur/issues/1095)) ([8d27e61](https://github.com/readur/readur/commit/8d27e61582fcc162f7222632daad3865771bff82))
* **rust:** Update crate sysinfo (0.40.3 ➔ 0.40.4) ([#1086](https://github.com/readur/readur/issues/1086)) ([c188bf2](https://github.com/readur/readur/commit/c188bf2dc528a2cf227c648b3fa51873724349b5))
* **rust:** Update crate uuid (1.29.2 ➔ 1.29.3) ([#1087](https://github.com/readur/readur/issues/1087)) ([cf7c909](https://github.com/readur/readur/commit/cf7c909657ca449fe70e407a6dfe69a3a7321213))
* **rust:** Update crate zip (9.5.1 ➔ 9.6.0) ([#1078](https://github.com/readur/readur/issues/1078)) ([7142939](https://github.com/readur/readur/commit/71429392163e2e7d4564e6ab66642bc3096a1339))
* **rust:** Update crate zip (9.6.0 ➔ 9.6.1) ([#1088](https://github.com/readur/readur/issues/1088)) ([702d437](https://github.com/readur/readur/commit/702d43710868f3f673cc40cadbb91d25ccc11106))
* **rust:** Update crate zip (9.6.1 ➔ 9.7.0) ([#1096](https://github.com/readur/readur/issues/1096)) ([db15ab2](https://github.com/readur/readur/commit/db15ab2e18a17a419406dcf2d9d231fa51c59418))
* **rust:** Update crate zip (9.7.0 ➔ 9.7.1) ([#1107](https://github.com/readur/readur/issues/1107)) ([3b26ba7](https://github.com/readur/readur/commit/3b26ba74114d35532b7d65777877cbc0177db9a6))
* **rust:** Update crate zip (9.7.1 ➔ 9.7.3) ([#1109](https://github.com/readur/readur/issues/1109)) ([9ac0027](https://github.com/readur/readur/commit/9ac0027eb7574c87303963fa2b4bdf7a9c74ed9b))

## [3.1.3](https://github.com/readur/readur/compare/v3.1.2...v3.1.3) (2026-11-15)


### Miscellaneous Chores

* **deps:** Update dependency ocrmypdf (17.13.0 ➔ 17.14.0) ([#1048](https://github.com/readur/readur/issues/1048)) ([89d74de](https://github.com/readur/readur/commit/89d74de0db53388af9cef45c1dbd889eb936f80f))
* **deps:** Update dependency ocrmypdf (17.14.0 ➔ 17.14.1) ([#1055](https://github.com/readur/readur/issues/1055)) ([b386377](https://github.com/readur/readur/commit/b386377f9171662021fde71d3d48129b689ed00c))
* **github-action:** Update action docker/login-action (v4.7.0 ➔ v4.8.0) ([#1033](https://github.com/readur/readur/issues/1033)) ([8c00c27](https://github.com/readur/readur/commit/8c00c276fecfd6757110240b90c06f314eaf26cd))
* **github-action:** Update action dtolnay/rust-toolchain (b725eda ➔ 3900882) ([#1067](https://github.com/readur/readur/issues/1067)) ([a777750](https://github.com/readur/readur/commit/a777750124501d68e93537d1f026c7bcef8bf68c))
* **github-action:** Update action github/codeql-action (v4.39.1 ➔ v4.39.2) ([#1024](https://github.com/readur/readur/issues/1024)) ([64900a8](https://github.com/readur/readur/commit/64900a82bf6df71d670043081d7cc1a22e996c69))
* **github-action:** Update action github/codeql-action (v4.39.2 ➔ v4.39.3) ([#1030](https://github.com/readur/readur/issues/1030)) ([cc5f9e5](https://github.com/readur/readur/commit/cc5f9e53a710ab1f5775c1e240de5f9d014c3c3c))
* **github-action:** Update action jdx/mise-action (v5.2.5 ➔ v5.2.6) ([#1020](https://github.com/readur/readur/issues/1020)) ([ea5c95a](https://github.com/readur/readur/commit/ea5c95a00d374c1fa00a06e950e5a1d63f1c6b7f))
* **github-action:** Update github-actions ([#1042](https://github.com/readur/readur/issues/1042)) ([f73d1bd](https://github.com/readur/readur/commit/f73d1bdbc439d3ce9d0f10f61e262eb1d309ee2f))
* **mise:** Update tool aqua:zizmorcore/zizmor (1.31.1 ➔ 1.32.0) ([#1023](https://github.com/readur/readur/issues/1023)) ([58cb945](https://github.com/readur/readur/commit/58cb94537f09abad7f6e6370f83bb2daa5e8f9c7))
* **mise:** Update tool node (26.13.0 ➔ v26.13.1) ([#1056](https://github.com/readur/readur/issues/1056)) ([b4448b9](https://github.com/readur/readur/commit/b4448b99a8198d8e04f47349cf0554715fe09141))
* **mise:** Update tool rust (1.99.1 ➔ 1.100.0) ([#1066](https://github.com/readur/readur/issues/1066)) ([9116afa](https://github.com/readur/readur/commit/9116afa685c17e27eb83bdd0fd8502570227d366))
* **npm:** Update dependency @playwright/test (1.64.1 ➔ 1.65.0) ([#1039](https://github.com/readur/readur/issues/1039)) ([513cfad](https://github.com/readur/readur/commit/513cfad2638782c49ad37a685abbdc3b4663d4f4))
* **npm:** Update dependency @testing-library/user-event (14.6.8 ➔ 14.6.9) ([#1058](https://github.com/readur/readur/issues/1058)) ([8b97121](https://github.com/readur/readur/commit/8b9712149f1ac7b17111c0c2196b87e7a58e7345))
* **npm:** Update dependency @testing-library/user-event (14.6.9 ➔ 14.6.10) ([#1068](https://github.com/readur/readur/issues/1068)) ([a56dc68](https://github.com/readur/readur/commit/a56dc68d575cf69b1593be7cd76332b333ea98c0))
* **npm:** Update dependency @vitejs/plugin-react (6.2.1 ➔ 6.3.0) ([#1052](https://github.com/readur/readur/issues/1052)) ([9e98bc0](https://github.com/readur/readur/commit/9e98bc0fc4bf4be0ae6f209d56428a79116b795e))
* **npm:** Update dependency axios (1.21.0 ➔ 1.21.1) ([#1053](https://github.com/readur/readur/issues/1053)) ([1672660](https://github.com/readur/readur/commit/16726601526695c8200434494ee6dd928321caf0))
* **npm:** Update dependency i18next (26.7.1 ➔ 26.7.2) ([#1035](https://github.com/readur/readur/issues/1035)) ([233654c](https://github.com/readur/readur/commit/233654c6965176febe972523942882c1ed98f2f1))
* **npm:** Update dependency i18next-browser-languagedetector (8.3.0 ➔ 8.3.0) ([#1018](https://github.com/readur/readur/issues/1018)) ([dbb0f1c](https://github.com/readur/readur/commit/dbb0f1c21015f3b4d94daa75b117e1c2847302de))
* **npm:** Update dependency i18next-http-backend (4.0.9 ➔ 4.0.10) ([#1026](https://github.com/readur/readur/issues/1026)) ([e5aa3ff](https://github.com/readur/readur/commit/e5aa3ffe5a6d22f55632c04aa6c259297fe16eaf))
* **npm:** Update dependency lucide-react (1.66.0 ➔ 1.67.0) ([#1025](https://github.com/readur/readur/issues/1025)) ([518bee7](https://github.com/readur/readur/commit/518bee71a1d88293b28cc2cbf137d23e47fb6398))
* **npm:** Update dependency lucide-react (1.67.0 ➔ 1.68.0) ([#1028](https://github.com/readur/readur/issues/1028)) ([beb1e1c](https://github.com/readur/readur/commit/beb1e1c556a2c58c76d0208404cbfbbefaa86d02))
* **npm:** Update dependency lucide-react (1.68.0 ➔ 1.69.0) ([#1034](https://github.com/readur/readur/issues/1034)) ([52d8142](https://github.com/readur/readur/commit/52d8142f1a5e86146196fcc2326ac6cdf37ead73))
* **npm:** Update dependency lucide-react (1.69.0 ➔ 1.70.0) ([#1041](https://github.com/readur/readur/issues/1041)) ([7faba43](https://github.com/readur/readur/commit/7faba43a9fc033d1264b8f5df754097c0c928bbe))
* **npm:** Update dependency lucide-react (1.70.0 ➔ 1.71.0) ([#1059](https://github.com/readur/readur/issues/1059)) ([8372812](https://github.com/readur/readur/commit/8372812aafd6c7fdd1d48559ee46cfb0c35e80cf))
* **npm:** Update dependency lucide-react (1.71.0 ➔ 1.72.0) ([#1064](https://github.com/readur/readur/issues/1064)) ([42479b3](https://github.com/readur/readur/commit/42479b38cbcbba21e15113a58d93800a7347c3d9))
* **npm:** Update dependency react-dropzone (20.1.4 ➔ 20.2.0) ([#1046](https://github.com/readur/readur/issues/1046)) ([30de69c](https://github.com/readur/readur/commit/30de69c2bf72887b5a7fb345601cf78ee7c76585))
* **npm:** Update dependency react-i18next (17.1.11 ➔ 17.1.12) ([#1027](https://github.com/readur/readur/issues/1027)) ([c5d90b6](https://github.com/readur/readur/commit/c5d90b6ddf1be4aa3883c72e8df795beca329227))
* **npm:** Update dependency react-i18next (17.1.12 ➔ 17.1.13) ([#1036](https://github.com/readur/readur/issues/1036)) ([36cf505](https://github.com/readur/readur/commit/36cf505d7beb2129eb4cb33e228dc56356e7cab4))
* **npm:** Update dependency vite (8.3.5 ➔ 8.3.6) ([#1032](https://github.com/readur/readur/issues/1032)) ([27466a8](https://github.com/readur/readur/commit/27466a843f3062865da65a61074d6819027c2380))
* **npm:** Update dependency vite (8.3.6 ➔ 8.3.7) ([#1051](https://github.com/readur/readur/issues/1051)) ([01bb17a](https://github.com/readur/readur/commit/01bb17a5f464b48871f7bd99de4c83a10495bcc2))
* **npm:** Update dependency vite (8.3.7 ➔ 8.3.8) ([#1063](https://github.com/readur/readur/issues/1063)) ([fa2ddf7](https://github.com/readur/readur/commit/fa2ddf70ea99536664029b3c5a1eeba7afdd27e8))
* **rust:** Update aws-sdk-rust monorepo ([#1057](https://github.com/readur/readur/issues/1057)) ([1d73fce](https://github.com/readur/readur/commit/1d73fce47f118aaedc4a368f9f5151d2a17d918d))
* **rust:** Update aws-sdk-rust monorepo ([#1061](https://github.com/readur/readur/issues/1061)) ([af56442](https://github.com/readur/readur/commit/af5644256c7d3377747bf23de83c859fd4ef9692))
* **rust:** Update crate aws-smithy-runtime-api (1.19.2 ➔ 1.20.0) ([#1044](https://github.com/readur/readur/issues/1044)) ([162598a](https://github.com/readur/readur/commit/162598af5daf2b77240d398aa7598356aa10b14f))
* **rust:** Update crate dav-server (0.11.0 ➔ 0.12.0) ([#1054](https://github.com/readur/readur/issues/1054)) ([4d8ae98](https://github.com/readur/readur/commit/4d8ae981241189d3e14846daf187b5418d3df61f))
* **rust:** Update crate kamadak-exif (0.6.1 ➔ 0.6.2) ([#1037](https://github.com/readur/readur/issues/1037)) ([ebecf58](https://github.com/readur/readur/commit/ebecf584856c7eff8f31c6b43c0772ae57ef02eb))
* **rust:** Update crate notify (8.2.1 ➔ 8.2.2) ([#1047](https://github.com/readur/readur/issues/1047)) ([d2d03c5](https://github.com/readur/readur/commit/d2d03c578c86777795720838933ca805dfc427bb))
* **rust:** Update crate sysinfo (0.40.1 ➔ 0.40.3) ([#1065](https://github.com/readur/readur/issues/1065)) ([99953e1](https://github.com/readur/readur/commit/99953e1ef1d24b3a583493ab971cd20ee87c325d))
* **rust:** Update crate uuid (1.29.0 ➔ 1.29.1) ([#1043](https://github.com/readur/readur/issues/1043)) ([6132a74](https://github.com/readur/readur/commit/6132a74321b98118c521b172dc1b6b2cb9775419))
* **rust:** Update crate uuid (1.29.1 ➔ 1.29.2) ([#1050](https://github.com/readur/readur/issues/1050)) ([d684606](https://github.com/readur/readur/commit/d684606652230fa5c87bc126608d5239065b53f1))
* **rust:** Update crate zip (9.2.2 ➔ 9.3.0) ([#1022](https://github.com/readur/readur/issues/1022)) ([48bb727](https://github.com/readur/readur/commit/48bb727ac0129b781fa261be19713f34eb419f70))
* **rust:** Update crate zip (9.3.0 ➔ 9.4.0) ([#1038](https://github.com/readur/readur/issues/1038)) ([e4811bc](https://github.com/readur/readur/commit/e4811bcb5096f06ad73dc454230333050463f77b))
* **rust:** Update crate zip (9.4.0 ➔ 9.4.1) ([#1040](https://github.com/readur/readur/issues/1040)) ([27e01c7](https://github.com/readur/readur/commit/27e01c7349649b830f7018468da735c5b604a93f))
* **rust:** Update crate zip (9.4.1 ➔ 9.4.2) ([#1045](https://github.com/readur/readur/issues/1045)) ([2cfb842](https://github.com/readur/readur/commit/2cfb842727edc4ddb3a7beee9f4604cbfcf1af0d))
* **rust:** Update crate zip (9.4.2 ➔ 9.5.0) ([#1049](https://github.com/readur/readur/issues/1049)) ([27a458c](https://github.com/readur/readur/commit/27a458cc22d976bc076b16064e279eeafe35de03))
* **rust:** Update crate zip (9.5.0 ➔ 9.5.1) ([#1062](https://github.com/readur/readur/issues/1062)) ([3d2a1d1](https://github.com/readur/readur/commit/3d2a1d133bf6e80caf12555eae285c260ff03a51))

## [3.1.2](https://github.com/readur/readur/compare/v3.1.1...v3.1.2) (2026-11-04)


### Bug Fixes

* **sync:** harden remote-source synchronization (WebDAV/Nextcloud, S3, local folder) ([#1016](https://github.com/readur/readur/issues/1016)) ([91e68d6](https://github.com/readur/readur/commit/91e68d6cd5f3740b4ecdd0f8cfc24929ba248249))


### Miscellaneous Chores

* **github-action:** Update github-actions ([#1014](https://github.com/readur/readur/issues/1014)) ([89e8fb1](https://github.com/readur/readur/commit/89e8fb1786d7c59dfdcc75b4fde2383c1402b672))
* **renovate-config:** Update config home-operations/renovate-presets (10.0.1 ➔ 11.0.0) ([#1015](https://github.com/readur/readur/issues/1015)) ([1aa24da](https://github.com/readur/readur/commit/1aa24da9f899617523dfee7f4d512083ef7de1a5))

## [3.1.1](https://github.com/readur/readur/compare/v3.1.0...v3.1.1) (2026-11-03)


### Bug Fixes

* **ci:** build leptonica-sys bindings against leptonica 1.86 on ubuntu-26.04 ([83ac6e6](https://github.com/readur/readur/commit/83ac6e6278c765c9db3637ffca93e0de9d334a41))
* **ci:** get main green again (file-length ratchet, stale TS bindings) ([0f1047f](https://github.com/readur/readur/commit/0f1047f26f23e07bab86b297532557e554569ab3))
* **ci:** get main green again (file-length ratchet, stale TS bindings) ([e69b09a](https://github.com/readur/readur/commit/e69b09a7e380d2ce23a5508c644cb0cd6221fb1e))
* **ci:** keep formatters off generated TS bindings; restore ts-rs Label.ts ([013944d](https://github.com/readur/readur/commit/013944dc42f0ff1d21a4c6aa8faceedc9feab255))
* **db:** strip U+0000 from every text/JSON bind in one place ([64e8a38](https://github.com/readur/readur/commit/64e8a383360df847d3f75a46c97827e2a132959c))
* **db:** strip U+0000 from every text/JSON bind in one place ([bcee4a6](https://github.com/readur/readur/commit/bcee4a603943074cd5602004b38eac5381df1197)), closes [#901](https://github.com/readur/readur/issues/901)
* **docs:** unblock the docs build (MkDocs-2 notice, pip cache poisoning) ([3762904](https://github.com/readur/readur/commit/37629049c6efe38152bdf9d462c4fd68d8a876f5))
* **docs:** unblock the docs build (MkDocs-2 notice, pip cache poisoning) ([e2df3a3](https://github.com/readur/readur/commit/e2df3a3133ff577187c1b7d6afc02ce43a1b6cb3))
* **ocr:** honour CONCURRENT_OCR_JOBS for the OCR worker ([3c52429](https://github.com/readur/readur/commit/3c5242969ced8e52dda625b4019520b0207cdd8f))
* **ocr:** honour CONCURRENT_OCR_JOBS for the OCR worker ([3142619](https://github.com/readur/readur/commit/3142619a5418a95f2e7149d044a62080a83fdc6d))
* **ocr:** sanitize the OCR queue's error and processed-image binds ([e3323e9](https://github.com/readur/readur/commit/e3323e976766bd4dedae6f1d8246d65a90a41608)), closes [#901](https://github.com/readur/readur/issues/901)
* **ocr:** stop skipping pages 1-9 when OCRing PDFs with 10+ pages ([f53861e](https://github.com/readur/readur/commit/f53861ed6f33e905c33f3c771d037c264ca39be3))
* **ocr:** stop skipping pages 1-9 when OCRing PDFs with 10+ pages ([3e5c9e4](https://github.com/readur/readur/commit/3e5c9e4498e2385d659109701ee4e748143770e2)), closes [#980](https://github.com/readur/readur/issues/980)
* render multipage PDF thumbnails without padded suffixes ([e63a660](https://github.com/readur/readur/commit/e63a6605dcfb42460326ffe5f119f5afed102c9c))
* render multipage PDF thumbnails without padded suffixes ([de37446](https://github.com/readur/readur/commit/de3744648902846fd6832e893706bec37aae5587))
* **renovate:** follow home-operations preset repo rename; inline local policy ([ee988ce](https://github.com/readur/readur/commit/ee988cecac306a62e7ecf57a1aaa3ef434715b5e))
* **renovate:** follow home-operations preset repo rename; inline local policy ([4fdc5ee](https://github.com/readur/readur/commit/4fdc5eeaa9632311fd1df3f3a2eb8fae2553b091)), closes [#986](https://github.com/readur/readur/issues/986)
* **security:** resolve open CodeQL alerts in workflows and OCR retry stats ([33a2d2c](https://github.com/readur/readur/commit/33a2d2c056f8f85f5fa0f8c41d9248ded3ffbccc))
* **security:** resolve open CodeQL alerts in workflows and OCR retry stats ([5a4a364](https://github.com/readur/readur/commit/5a4a3644ceee90e3715788c7d771659ae443f06e))


### Documentation

* point dev guides at the paths that exist now ([74a4abe](https://github.com/readur/readur/commit/74a4abe1bf086482a301c714246b33c4c34239db))


### Styles

* **ocr:** rustfmt the touched ocr modules (format on touch) ([655e12a](https://github.com/readur/readur/commit/655e12acfe68a22cd83a2cc740e518a6b5a831ba))


### Tests

* postgres:18 and per-test databases cloned from a migrated template ([fed7f60](https://github.com/readur/readur/commit/fed7f60d1f7b04bbf56f8bc97feff2db7302a5b5))
* postgres:18 and per-test databases cloned from a migrated template ([08fe6b4](https://github.com/readur/readur/commit/08fe6b41155ea5c7cc81ccf43a2a2d0522cda3c0))
* test_helpers' database helpers also clone the template ([ef1fe5b](https://github.com/readur/readur/commit/ef1fe5b2cfafba0714c263bea4e0930e386edd53))
* **webdav:** expect U+0000 stripped from stored etags ([18482c8](https://github.com/readur/readur/commit/18482c87f8c2e3550c5f6796bf595d83372756e4)), closes [#901](https://github.com/readur/readur/issues/901)


### Build System

* **deps:** testcontainers 0.27 and testcontainers-modules 0.15 ([349f1b9](https://github.com/readur/readur/commit/349f1b919f4a34ceeb799b70f55f8c7ab8ead07d))


### Continuous Integration

* **docs:** skip the Cloudflare preview deploy on fork PRs ([3466ad0](https://github.com/readur/readur/commit/3466ad0b525d58041d91db293507e5ec4b6caf88))
* **docs:** skip the Cloudflare preview deploy on fork PRs ([5c8b341](https://github.com/readur/readur/commit/5c8b341dc71b2e181d6d21d8f9b9aee0d4b7f60e))


### Miscellaneous Chores

* **container:** Update image sigoden/dufs (v0.46.0 ➔ v0.47.0) ([#996](https://github.com/readur/readur/issues/996)) ([d969e71](https://github.com/readur/readur/commit/d969e713166fcf713b9be787bee3f3b33e218a9b))
* **db:** remove uncompiled src/db_guardrails.rs ([8336434](https://github.com/readur/readur/commit/833643408846e630a70d97862a88925f415fc614)), closes [#901](https://github.com/readur/readur/issues/901)
* **deps:** Lock file maintenance (npm) ([#883](https://github.com/readur/readur/issues/883)) ([77cc810](https://github.com/readur/readur/commit/77cc8102d4b70bc59ca65927243ee09ac7245b04))
* **github-action:** Update github-actions ([#862](https://github.com/readur/readur/issues/862)) ([6c237f4](https://github.com/readur/readur/commit/6c237f48f9fbca0b288ec8bf9e8cebb5af2e3d9e))
* **github-action:** Update github-actions ([#960](https://github.com/readur/readur/issues/960)) ([401fdd4](https://github.com/readur/readur/commit/401fdd4ab30da2847fc6f1206a2af92b48054d99))
* **helm:** Update chart common (4.6.2 ➔ 5.3.0) ([#675](https://github.com/readur/readur/issues/675)) ([39cc346](https://github.com/readur/readur/commit/39cc34637d804cc5ece4a9147aeb87e36436d4f6))
* **mise:** Update mise tools ([#968](https://github.com/readur/readur/issues/968)) ([0115b14](https://github.com/readur/readur/commit/0115b1445f61c5ddcce13865f294bf9b35cf0bf4))
* **mise:** Update tool node (24.21.0 ➔ v24.22.2) ([#919](https://github.com/readur/readur/issues/919)) ([058368a](https://github.com/readur/readur/commit/058368af252cd959317f74749458c6280e5d85ba))
* **mise:** Update tool node (24.22.2 ➔ v26.13.0) ([#985](https://github.com/readur/readur/issues/985)) ([3bba8bd](https://github.com/readur/readur/commit/3bba8bdaa0f37766ff6eec8313e95dd2d35c352c))
* **mise:** Update tool rust ([e66a20a](https://github.com/readur/readur/commit/e66a20a6811f1a4dd4ef388bae488475761c7712))
* **mise:** Update tool rust ([aa26a98](https://github.com/readur/readur/commit/aa26a9886ecab3114b820a022b60de11ccd0675a))
* **npm:** Update dependency @playwright/test (1.64.0 ➔ 1.64.1) ([#974](https://github.com/readur/readur/issues/974)) ([e984510](https://github.com/readur/readur/commit/e98451004c0553fbee0a4fce2426aabf6ef00fb8))
* **npm:** Update dependency @testing-library/jest-dom (6.9.1 ➔ 7.0.1) ([#791](https://github.com/readur/readur/issues/791)) ([63f6454](https://github.com/readur/readur/commit/63f6454187c95a7b5f973108c6a9a9ebb46908ff))
* **npm:** Update dependency @testing-library/user-event (14.6.7 ➔ 14.6.8) ([#969](https://github.com/readur/readur/issues/969)) ([01dbf4c](https://github.com/readur/readur/commit/01dbf4c1394955cdeaa495fe52c6ea62ae209313))
* **npm:** Update dependency @vitejs/plugin-react (5.2.0 ➔ 6.2.1) ([#588](https://github.com/readur/readur/issues/588)) ([887a5c8](https://github.com/readur/readur/commit/887a5c826c3169bbabacd4db05495ef2494bf3eb))
* **npm:** Update dependency axios (1.15.0 ➔ 1.21.0) ([#847](https://github.com/readur/readur/issues/847)) ([120c989](https://github.com/readur/readur/commit/120c9890916c176136d55fb8879ac4b668407220))
* **npm:** Update dependency i18next (25.10.10 ➔ 26.7.1) ([#618](https://github.com/readur/readur/issues/618)) ([6b89462](https://github.com/readur/readur/commit/6b89462878a8d5cbe7070818838d4e330895cb38))
* **npm:** Update dependency i18next-browser-languagedetector (8.2.1 ➔ 8.2.4) ([#983](https://github.com/readur/readur/issues/983)) ([a81c0cf](https://github.com/readur/readur/commit/a81c0cfa59d90bbf6bd5717124563de4fdbef2da))
* **npm:** Update dependency i18next-http-backend (3.0.6 ➔ 4.0.9) ([#674](https://github.com/readur/readur/issues/674)) ([e3d6df4](https://github.com/readur/readur/commit/e3d6df4c39a07326135ddfa82868e238b2fc582f))
* **npm:** Update dependency jsdom (29.1.1 ➔ 30.1.3) ([#807](https://github.com/readur/readur/issues/807)) ([024e951](https://github.com/readur/readur/commit/024e9514b9d6be8cc2b92ddafb7c6cb945e997f4))
* **npm:** Update dependency lucide-react (1.55.0 ➔ 1.65.0) ([#971](https://github.com/readur/readur/issues/971)) ([a16abfe](https://github.com/readur/readur/commit/a16abfea6a1d1e8a4480b6ff2c8e3a4b0bc015c7))
* **npm:** Update dependency lucide-react (1.66.0 ➔ 1.66.0) ([#1013](https://github.com/readur/readur/issues/1013)) ([203ded9](https://github.com/readur/readur/commit/203ded9c199bbe372b6520dde6d7595f912952f0))
* **npm:** Update dependency react-aria-components (1.21.1 ➔ 1.22.1) ([#950](https://github.com/readur/readur/issues/950)) ([0049692](https://github.com/readur/readur/commit/00496921acee83dd6065dce021224add7f941610))
* **npm:** Update dependency react-dropzone (15.0.0 ➔ 20.1.4) ([#815](https://github.com/readur/readur/issues/815)) ([c45cd56](https://github.com/readur/readur/commit/c45cd56a6af9fc0b760adf13d3d5f6c608ce4ee4))
* **npm:** Update dependency react-i18next (16.6.6 ➔ 17.1.11) ([#617](https://github.com/readur/readur/issues/617)) ([a78f5a0](https://github.com/readur/readur/commit/a78f5a07508daa451c935e9487520e0210e5aca7))
* **npm:** Update dependency react-router-dom (7.18.4 ➔ 7.18.5) ([#995](https://github.com/readur/readur/issues/995)) ([709bcac](https://github.com/readur/readur/commit/709bcac5cf46d86104bee3eb2de5475164738325))
* **npm:** Update dependency typescript (5.9.3 ➔ 7.0.2) ([#757](https://github.com/readur/readur/issues/757)) ([fe9c94e](https://github.com/readur/readur/commit/fe9c94e377307e54735d7cce88f6bfeb055802a9))
* **npm:** Update dependency uuid (13.0.2 ➔ 14.0.3) ([#652](https://github.com/readur/readur/issues/652)) ([e4fd93f](https://github.com/readur/readur/commit/e4fd93f5e16819d4b3dc7d298d84658a48fe0b64))
* **npm:** Update dependency vite (7.3.7 ➔ 8.3.5) ([#589](https://github.com/readur/readur/issues/589)) ([b61dc15](https://github.com/readur/readur/commit/b61dc159d0f1a29e70634f38eb5c56ba9564aa27))
* **npm:** Update react monorepo (19.3.0 ➔ 19.3.1) ([#976](https://github.com/readur/readur/issues/976)) ([c13d3ea](https://github.com/readur/readur/commit/c13d3eabf2ee2a4f013bb019db6c28dfb7c6d98f))
* **npm:** Update vitest monorepo (3.2.7 ➔ 5.1.0) ([#16](https://github.com/readur/readur/issues/16)) ([ed7fe11](https://github.com/readur/readur/commit/ed7fe11d23ec7bef42d8251b4c0ab577d3ebe429))
* **renovate:** group testcontainers with testcontainers-modules ([fc00821](https://github.com/readur/readur/commit/fc008213d3e2a7083c63a77b9a77ba885b0b5add))
* **renovate:** group testcontainers with testcontainers-modules ([728ee7b](https://github.com/readur/readur/commit/728ee7b2b00df42e473daca2e94d6fc5ac7ce246))
* **rust:** Update aws-sdk-rust monorepo ([#981](https://github.com/readur/readur/issues/981)) ([94b5e38](https://github.com/readur/readur/commit/94b5e38ed0303abb13b2ade9008c4d0a8ecf6730))
* **rust:** Update crate imageproc (0.25.1 ➔ 0.27.0) ([#997](https://github.com/readur/readur/issues/997)) ([7cadb16](https://github.com/readur/readur/commit/7cadb1681a3195c68c0acbe27e57dbcc2acaa57b))
* **rust:** Update crate jsonwebtoken (9.3.1 ➔ 11.1.0) ([#804](https://github.com/readur/readur/issues/804)) ([91a2a6c](https://github.com/readur/readur/commit/91a2a6cf11b131a940e4e04c5e07a8336f89bb4b))
* **rust:** Update crate libc (0.2.189 ➔ 0.2.191) ([#1009](https://github.com/readur/readur/issues/1009)) ([a45c225](https://github.com/readur/readur/commit/a45c225b9e3e7cbd8122b76d369ff14a1c96a378))
* **rust:** Update crate notify (8.2.0 ➔ 8.2.1) ([#984](https://github.com/readur/readur/issues/984)) ([3586079](https://github.com/readur/readur/commit/35860799def63b9ca5ac7790240dfeffbd446885))
* **rust:** Update crate quick-xml (0.37.5 ➔ 0.42.0) ([#998](https://github.com/readur/readur/issues/998)) ([0d3a049](https://github.com/readur/readur/commit/0d3a049dcaf2279633f82e2aec4cb76012674beb))
* **rust:** Update crate rand (0.9.5 ➔ 0.10.3) ([#999](https://github.com/readur/readur/issues/999)) ([3167e40](https://github.com/readur/readur/commit/3167e40a65c7c7ab9d382b9e1d71ee9fa278014b))
* **rust:** Update crate reqwest (0.12.28 ➔ 0.13.5) ([#1000](https://github.com/readur/readur/issues/1000)) ([a1030f2](https://github.com/readur/readur/commit/a1030f2bb43b97b71a988393a51f6479738af894))
* **rust:** Update crate rust_xlsxwriter (0.99.1 ➔ 0.102.0) ([#1001](https://github.com/readur/readur/issues/1001)) ([ecda56b](https://github.com/readur/readur/commit/ecda56bf934dd9d646e328471aa20d2a0425c8dc))
* **rust:** Update crate serde_json (1.0.152 ➔ 1.0.154) ([#965](https://github.com/readur/readur/issues/965)) ([7b68647](https://github.com/readur/readur/commit/7b68647106dbea8d5433097de09eddcc5ea4e233))
* **rust:** Update crate sha2 (0.10.9 ➔ 0.11.1) ([#1002](https://github.com/readur/readur/issues/1002)) ([179c785](https://github.com/readur/readur/commit/179c7851f8c60fc4567a86a8cf2cf5777fcad23c))
* **rust:** Update crate sha2 (0.11.0 ➔ 0.11.1) ([#1007](https://github.com/readur/readur/issues/1007)) ([b1b2393](https://github.com/readur/readur/commit/b1b23931f8fa0bb55167a6cb929cc10f08ba2f0d))
* **rust:** Update crate sqlx (0.8.6 ➔ 0.9.0) ([#1003](https://github.com/readur/readur/issues/1003)) ([92ca0be](https://github.com/readur/readur/commit/92ca0be0b27660548da42cb00731037658946702))
* **rust:** Update crate sysinfo (0.39.6 ➔ 0.40.1) ([#1004](https://github.com/readur/readur/issues/1004)) ([ca4f7d6](https://github.com/readur/readur/commit/ca4f7d69e49ebb03a99587040fa1bb943f5dd3d9))
* **rust:** Update crate tokio (1.53.2 ➔ 1.54.1) ([#972](https://github.com/readur/readur/issues/972)) ([4f70820](https://github.com/readur/readur/commit/4f708206d01948ed619d4c0e0b637893a229d909))
* **rust:** Update crate uuid (1.28.0 ➔ 1.29.0) ([#982](https://github.com/readur/readur/issues/982)) ([5381a23](https://github.com/readur/readur/commit/5381a23438b60348145785004199015c035b73dc))
* **rust:** Update crate zip (8.6.0 ➔ 9.2.2) ([#946](https://github.com/readur/readur/issues/946)) ([84cb6be](https://github.com/readur/readur/commit/84cb6bee36c528456951c1addc2d2923ed4ef1ef))
* **rust:** Update utoipa monorepo ([#908](https://github.com/readur/readur/issues/908)) ([e7146e5](https://github.com/readur/readur/commit/e7146e548e2ab4e208d88d4677984907b9f42270))

## [3.1.0](https://github.com/readur/readur/compare/v3.0.0...v3.1.0) (2026-10-13)


### Features

* **container:** update image rust (1.98 → 1.99) ([#923](https://github.com/readur/readur/issues/923)) ([eb29c1f](https://github.com/readur/readur/commit/eb29c1f9c1c7836956b2568a0c069deee2f963a6))
* **dev:** primitive gallery at /dev/ui; fix SourceBadge tile class collision ([78d6af0](https://github.com/readur/readur/commit/78d6af0955a33de7f689b7fff1332d41f12b38fd))
* **document:** clicking an image in the drawer opens it full size in a new tab ([32eebad](https://github.com/readur/readur/commit/32eebad91df2c85815aa94880f7c0fdf50fadbdd))
* **document:** document drawer — head, labels saved at once, preview on top, Text/Details/Comments/Share tabs ([7bc02ca](https://github.com/readur/readur/commit/7bc02ca1968923e5ff69948d21a28a39bdbc1c2e))
* **document:** drag the dotted handle between the file and the tabs to resize them (remembered) ([9a1a275](https://github.com/readur/readur/commit/9a1a275976ec5f8f0b06b329b1241bfcd89da5c2))
* **document:** drawer context — list registration, ?document= opener, change event ([ccca3c5](https://github.com/readur/readur/commit/ccca3c553dc508da1a83692fe12c50ff2ace1c57))
* **document:** remove a label straight from its chip ([5d2699c](https://github.com/readur/readur/commit/5d2699cba1380496484a14a6ac9837ec77568132))
* **document:** the drawer's actions sit in a bar along its bottom ([9fcf152](https://github.com/readur/readur/commit/9fcf15290deeb1ae2e175a2455d058d65df50409))
* every document link opens the drawer over the current page ([75a73a9](https://github.com/readur/readur/commit/75a73a9aebef8716960e289562e735a058d8f39e))
* **home:** mockup layout — pipeline, needs attention, sources, just arrived ([220fb08](https://github.com/readur/readur/commit/220fb08df3aca2faa26a6b721288515dc73e74cf))
* **intake:** failed-OCR and import-failure details follow ?failure= and ?import= ([8f527a5](https://github.com/readur/readur/commit/8f527a5ee8ad0d7c78f1ecaf0c4172d97e5b5338))
* **labels:** every account owns its default labels; no more system labels ([86ba225](https://github.com/readur/readur/commit/86ba225e017d68394a3987cdd9adbd920dd48435))
* **labels:** one kind of label in the UI; every label can be edited, deleted and detached ([f18c97a](https://github.com/readur/readur/commit/f18c97a5550fd68de3a836b5eb1eab33a84cd826))
* **library:** clicking the preview in the detail drawer opens the document ([4a9cc78](https://github.com/readur/readur/commit/4a9cc78b4020271bd3c4fb112bb4255031cd219f))
* **library:** Library and Search open documents in the global drawer ([d3d35a6](https://github.com/readur/readur/commit/d3d35a6414c5d2b79fc89bc530459e1f219dea58))
* **library:** thumbnail-first document cards with metadata, live OCR status ([120755d](https://github.com/readur/readur/commit/120755daa0be0f18914f7eb521066b5a9fe5eccd))
* **lib:** useDrawerParam keeps an open drawer in the URL ([6286457](https://github.com/readur/readur/commit/62864578fcf8f640088cb89dc1bffadaf2b48a90))
* **npm:** update dependency @playwright/test (1.63.0 → 1.64.0) ([#949](https://github.com/readur/readur/issues/949)) ([70f15bc](https://github.com/readur/readur/commit/70f15bcc9567057f79864ed30422f5c399c33945))
* **npm:** update dependency lucide-react (1.48.0 → 1.49.0) ([#925](https://github.com/readur/readur/issues/925)) ([dca6c9d](https://github.com/readur/readur/commit/dca6c9def36b669fad625d7d71445550d2dcbb4e))
* **npm:** update dependency lucide-react (1.49.0 → 1.48.0) ([#918](https://github.com/readur/readur/issues/918)) ([6cb8e68](https://github.com/readur/readur/commit/6cb8e68039c50dff9121511c6f7c5762ccac10c2))
* **npm:** update dependency lucide-react (1.49.0 → 1.50.0) ([#932](https://github.com/readur/readur/issues/932)) ([645ae6f](https://github.com/readur/readur/commit/645ae6fee9f2a0747112113e95f4bdc158e6c236))
* **npm:** update dependency lucide-react (1.50.0 → 1.51.0) ([#935](https://github.com/readur/readur/issues/935)) ([e4fea08](https://github.com/readur/readur/commit/e4fea08f21380cd4e804e55511cea601b18d776b))
* **npm:** update dependency lucide-react (1.51.0 → 1.52.0) ([#939](https://github.com/readur/readur/issues/939)) ([8570ff3](https://github.com/readur/readur/commit/8570ff340935283f801691c24d6ed5d5c23f1d5a))
* **npm:** update dependency lucide-react (1.52.0 → 1.53.0) ([#951](https://github.com/readur/readur/issues/951)) ([75e3556](https://github.com/readur/readur/commit/75e35560ba5c31dd8707ac67790b83b4d34e9fe2))
* **npm:** update dependency lucide-react (1.53.0 → 1.54.0) ([#954](https://github.com/readur/readur/issues/954)) ([1a9d26b](https://github.com/readur/readur/commit/1a9d26bcf1eec213882f9ae5fa8caf0d40d25620))
* **npm:** update dependency lucide-react (1.54.0 → 1.55.0) ([#957](https://github.com/readur/readur/issues/957)) ([df56160](https://github.com/readur/readur/commit/df56160cbf2b5a24ac15517ce6e02b60d4ca3f04))
* **pwa:** installable app — manifest, iOS home-screen tags, square icons, safe areas ([d5e9d3e](https://github.com/readur/readur/commit/d5e9d3e5fb38ed07e6d7a63603cc5f95442393b3))
* **routes:** /documents/:id redirects to the drawer; remove the document page ([dd08ae1](https://github.com/readur/readur/commit/dd08ae14064e600d0a337e5f7cebcaf5d43c4a63))
* **rust:** update aws-sdk-rust monorepo ([#926](https://github.com/readur/readur/issues/926)) ([7d5b7ec](https://github.com/readur/readur/commit/7d5b7ecc6343023fd101a08bc89de2d389711283))
* **rust:** update crate aws-sdk-s3 (1.151.0 → 1.152.0) ([#930](https://github.com/readur/readur/issues/930)) ([7b06b0b](https://github.com/readur/readur/commit/7b06b0bbdb412a7d15cfb112f18f1da6376d466e))
* **rust:** update crate dav-server (0.10.0 → 0.11.0) ([#849](https://github.com/readur/readur/issues/849)) ([14603af](https://github.com/readur/readur/commit/14603af56de173cb814367973a75aa1d6dab728a))
* **rust:** update crate hyper (1.11.1 → 1.12.0) ([#947](https://github.com/readur/readur/issues/947)) ([7f49c23](https://github.com/readur/readur/commit/7f49c23ca2321a8c2a3ac2e56e97cfe7e8e51504))
* **rust:** update crate infer (0.19.0 → 0.22.0) ([#851](https://github.com/readur/readur/issues/851)) ([f9ab240](https://github.com/readur/readur/commit/f9ab2408a1ea10c1bda51a2201450ddbdcf527a5))
* **rust:** update crate rust_xlsxwriter (0.94.1 → 0.99.1) ([#855](https://github.com/readur/readur/issues/855)) ([5682e4e](https://github.com/readur/readur/commit/5682e4e8604f29f9971d80378de9f6f4f5bd029a))
* **rust:** update crate uuid (1.26.1 → 1.27.0) ([#934](https://github.com/readur/readur/issues/934)) ([cad3f73](https://github.com/readur/readur/commit/cad3f731c0bd0321ebae091e2f9e98fd527e421f))
* **rust:** update crate uuid (1.27.0 → 1.28.0) ([#956](https://github.com/readur/readur/issues/956)) ([e2dd3a5](https://github.com/readur/readur/commit/e2dd3a5d4ccc14922e3baab43862d3e2d45ca18a))
* **shell:** a progress toast follows every running sync ([4ea59aa](https://github.com/readur/readur/commit/4ea59aa0b412f1136f7f3762b1f185d4b67e282c))
* **shell:** document drawer opens over any page from ?document= ([4f99862](https://github.com/readur/readur/commit/4f99862529eaacb097a6ea3ffdfc94644ed6eef1))
* **shell:** drag the phone menu open with a sideways swipe anywhere; it follows the finger ([ecfb7d6](https://github.com/readur/readur/commit/ecfb7d6c0b2a952070f6724620d9038786db886e))
* **shell:** library count in the nav, source icon tiles, roomier user row ([2435487](https://github.com/readur/readur/commit/243548765976cc886272e47bb5acda942373418f))
* **shell:** the Search destination is now "Advanced search" (nav and page title) ([e022561](https://github.com/readur/readur/commit/e022561c9eb8921ea57083a483855c4db842cfae))
* **sources:** connection details follow ?source= — rows write it, Back closes, unknown ids drop ([65a83eb](https://github.com/readur/readur/commit/65a83eb3c04a53831fc32ef34062b7b0b318ae7b))
* **sources:** give connections and the watch folder their own Sources page ([5811a7b](https://github.com/readur/readur/commit/5811a7b9f526f32f83819f2d58dd5a449e26659d))
* **theme:** Indigo & Amber scheme; warning moves to orange, src-1/src-8 clear the new accent ([c81f7f3](https://github.com/readur/readur/commit/c81f7f3c902104d71aca90e730acb6ad414e478a))
* **ui:** bigger grab areas for the drawer's resize handles, same look ([f974bee](https://github.com/readur/readur/commit/f974beed5c9d9ff9c6bf42bf560da025c55742cc))
* **ui:** ChoiceTile/ChoiceGroup, M3 switch, Studio checkbox ([918496e](https://github.com/readur/readur/commit/918496ef914c9ad51cc4345731f7656e45de5d92))
* **ui:** complete rebuild ([aba6a41](https://github.com/readur/readur/commit/aba6a41e6fd22cfe93326caabce8f83bc1269268))
* **ui:** contained BoardTable with zebra and accent selection edge ([502f1fb](https://github.com/readur/readur/commit/502f1fbffa51a3ef71d7f4dbef8d0c90f3f2dd40))
* **ui:** DocumentCard primitive (thumbnail-first) ([d6fdc83](https://github.com/readur/readur/commit/d6fdc8363a828ef40682db0e71b5ef1fc5548d92))
* **ui:** dot/spinner StatusMark, quiet ChangeTag and Kbd ([ac6b709](https://github.com/readur/readur/commit/ac6b709d98269e36430e714a391df1090af4bbe2))
* **ui:** floating slide-over, spotlight palette with preview, surface bulk bar ([69273f7](https://github.com/readur/readur/commit/69273f7c969ab3f606b55a5b67bdd50fba1ea148))
* **ui:** illustrated empty state, shimmer skeleton, numbered pagination ([aee7616](https://github.com/readur/readur/commit/aee7616fd309943b029408ac614985f324f33f18))
* **ui:** one Notice primitive (stripe card); striped toasts with timer ([d270be2](https://github.com/readur/readur/commit/d270be2fcca8709de9c09fcd18091342ae6e1c8a))
* **ui:** outlined Studio fields and tinted-selection listbox ([225a37d](https://github.com/readur/readur/commit/225a37d1109ef71d7133f4cd1939eb821b4de749))
* **ui:** ProgressBar and OutcomeBar primitives ([eaa6f97](https://github.com/readur/readur/commit/eaa6f97a91d522ef3734aacbb47582daa7293b7e))
* **ui:** promote Facts into ui as definition-list card; restyle Pass ([e2aea6d](https://github.com/readur/readur/commit/e2aea6d8f8649d4edf7a10c8b9ea40efcea3f6d7))
* **ui:** promote label chip to ui as dot pill; Studio filter chips ([7b72301](https://github.com/readur/readur/commit/7b723012c2e5cd487154b4d2b6a5032f8383eb9a))
* **ui:** promote Segmented to ui; underline tabs ([8dac50a](https://github.com/readur/readur/commit/8dac50aba33d4554910f17ac0a5b707994e4b898))
* **ui:** promote SourceBadge to ui as hue icon tile ([e550d0a](https://github.com/readur/readur/commit/e550d0a89a6378847b1969b5736c0be63994d2ab))
* **ui:** React Aria links carry router state ([67f2d0f](https://github.com/readur/readur/commit/67f2d0f6c2a8a83f5ca6b0c409c875478eaf6e63))
* **ui:** resizable drawers open at half the window and grow to 85% ([f1fd2a0](https://github.com/readur/readur/commit/f1fd2a083c58ad223e8dec8f4df301b788305d8a))
* **ui:** resizable slide-over with a grab handle; panels animate out ([e39300e](https://github.com/readur/readur/commit/e39300e811b071fbac40012dbffe7e9391ce3d1b))
* **ui:** row errors live in a status tooltip, rows stay one line ([1d2dbb0](https://github.com/readur/readur/commit/1d2dbb0b600ec061a522e281e99b4e336d98cd18))
* **ui:** SlideOver fill layout, opening share, arrow-key opt-out ([3c91d07](https://github.com/readur/readur/commit/3c91d075faf423b61fd4028a1bb50b10fdfa4be2))
* **ui:** Spinner, Card and Avatar primitives ([b7eceae](https://github.com/readur/readur/commit/b7eceae7ee76dda388eee49b1e58db9ea2844a61))
* **ui:** Studio buttons, soft-square icon buttons, tooltip arrow ([5ff4d1e](https://github.com/readur/readur/commit/5ff4d1e22852a00063b697ee76957809070015a1))
* **ui:** Studio tokens, teal accent, Plus Jakarta Sans + JetBrains Mono ([c817985](https://github.com/readur/readur/commit/c817985f23e2396da9ef4aa84517a1656d33f291))
* **ui:** top-anchored dialog with icon tile, grouped menus ([05ab51a](https://github.com/readur/readur/commit/05ab51adb6a33736ecd1084614701a917ad3be75))


### Bug Fixes

* **deps:** resolve the font packages from the public npm registry ([18600bb](https://github.com/readur/readur/commit/18600bb6d202adb6456852f557c01df0f4fcb671))
* **dev:** stop cargo-watch restart loop in dev compose ([fda8c33](https://github.com/readur/readur/commit/fda8c3302c4d2641069a3867fda8c7b4cb92ecde))
* **document:** an older failed label save no longer restores labels on the list row ([bd5c74d](https://github.com/readur/readur/commit/bd5c74d27c6a6d2da51e1ccdb13bd70559bc42b5))
* **drawers:** a second close() before the URL changes no longer goes back twice ([3274f28](https://github.com/readur/readur/commit/3274f28d905932f4cc02a25a28dceb74bc710b3d))
* **library:** a slow OCR poll can't bring back older rows or undo a drawer change ([8a814e4](https://github.com/readur/readur/commit/8a814e45b10ef64ab1df81f73b86a5693f587d52))
* **library:** URL updates keep params that are not the Library's ([5f55b41](https://github.com/readur/readur/commit/5f55b41799e54d8577251bcc56559ea898960397))
* **mobile:** 16px text fields on touch screens so iOS stops zooming the page in ([be45f9c](https://github.com/readur/readur/commit/be45f9cd65be5f2139981057c90044fdd8ca02b5))
* **npm:** update dependency @types/node (22.20.4 → 22.20.5) ([#931](https://github.com/readur/readur/issues/931)) ([bc6500a](https://github.com/readur/readur/commit/bc6500a5435abbc58583df56ce7d53462fb525cf))
* **npm:** update dependency vite (7.3.6 → 7.3.7) ([#945](https://github.com/readur/readur/issues/945)) ([ca258e7](https://github.com/readur/readur/commit/ca258e752e36821687883454d5ee9e1a35cb0d1f))
* **rust:** update crate serde_json (1.0.151 → 1.0.152) ([#958](https://github.com/readur/readur/issues/958)) ([af2509f](https://github.com/readur/readur/commit/af2509fb162c8366d4655fb053dc0f40f4d931b4))
* **rust:** update crate tokio (1.53.1 → 1.53.2) ([#936](https://github.com/readur/readur/issues/936)) ([7c22d5e](https://github.com/readur/readur/commit/7c22d5e116162ce47265e2026feb4e6358f72259))
* **rust:** update crate tokio-util (0.7.19 → 0.7.20) ([#955](https://github.com/readur/readur/issues/955)) ([c7ceda8](https://github.com/readur/readur/commit/c7ceda846eb4568586cea9983e99cb51a946befc))
* **seed:** forward ADMIN_* through compose and treat a blank ADMIN_PASSWORD as unset ([27226c0](https://github.com/readur/readur/commit/27226c00010b3187d89b35aa808d2a173584a076))
* **shell:** phone tab bar says "Search", icons line up and labels stay on one line ([6f65163](https://github.com/readur/readur/commit/6f65163c448bea7c68ce3cd6cf5e225a25f4edfd))
* **sources:** watched folders wrap one per line in the details panel; PassCell wrap ([177da53](https://github.com/readur/readur/commit/177da53471e776536479ce803f46cc0411acd4f2))
* **ui:** drawer preview leaves room for the tabs at 900px; SlideOver grab handle hidden on phones ([4ea9622](https://github.com/readur/readur/commit/4ea962251e75131a4c0a573336633a20023537d9))
* **ui:** IconButton passes the button to the caller's ref as well as its own ([5309760](https://github.com/readur/readur/commit/530976027a9150b0c949984077b4e5dd16e368c2))
* **ui:** New/Changed tag sits in the card's status row; the ring outlines the card ([3cfb9a6](https://github.com/readur/readur/commit/3cfb9a6c29a300ef9cdef91ed21eccab349d2bf8))
* **ui:** previews fill the card well, status words keep descenders, 4-up Just arrived ([5dd57e7](https://github.com/readur/readur/commit/5dd57e76fec6dbb34307f28a09f9b460a6e3b933))
* **ui:** review fixes — backend source types, dialog fits viewport, invalid label colours, quiet palette preview ([02a4592](https://github.com/readur/readur/commit/02a4592a8f47e36a4f7d954456804b70a9b2d045))
* **ui:** scope Progress tones and source slots to their own components ([871a24f](https://github.com/readur/readur/commit/871a24f75f12b1079f618abcf38ea4635ca23325))
* **ui:** system label detachment and deletion ([2e0d187](https://github.com/readur/readur/commit/2e0d187c225bdf77149a810311463ce2fa0d1564))
* **ui:** tab rows no longer show a stray vertical scrollbar; hairline is an inset line ([9adf79f](https://github.com/readur/readur/commit/9adf79ffac608aca68c26a95ee36eba255f134e9))
* **ui:** toasts pause while hovered, drain bar included ([208e0c9](https://github.com/readur/readur/commit/208e0c9cd4ad5afaaa3f1da3084b738f5223e034))


### Code Refactoring

* **document:** lift comment loading into useComments (count, polling only when shown) ([bb1948e](https://github.com/readur/readur/commit/bb1948eb4cca0c9d7bce2f05f767409ad33af7f8))


### Documentation

* add Studio design system v3 spec ([eea3db5](https://github.com/readur/readur/commit/eea3db5f4dd9f7f3d828bb1229d2be9009603c8e))
* labels are per account; describe the five default labels ([09dfb43](https://github.com/readur/readur/commit/09dfb43dca6c17181a8a68f9eff25c0f2cbbc936))
* new screenshots of the redesigned UI and a gallery that matches them ([6b59fd0](https://github.com/readur/readur/commit/6b59fd09767688877d4bdb91d9b103b3d627a1bc))
* readur-design-system skill and Studio DESIGN.md ([579656a](https://github.com/readur/readur/commit/579656a4e529876e840c120795a4379e8387763c))
* retake the phone screenshots with the aligned tab bar ([310421e](https://github.com/readur/readur/commit/310421e41e15df065fe806664874fc68d7f8b2d8))
* **skill:** ButtonLink, SourceTile, StatusMark label, resizable SlideOver ([af3ecd9](https://github.com/readur/readur/commit/af3ecd94565054905ae82f03ddcc1ee512a5db5b))
* **skill:** drawers live in the URL; the document drawer; SlideOver fill/share/own-arrows ([5eb4a1b](https://github.com/readur/readur/commit/5eb4a1bf7e63a2f562ef07d12c108c6bec01b85f))
* **skill:** row errors via StatusMark reason, disabledReason, progress toasts ([cb0f78d](https://github.com/readur/readur/commit/cb0f78d0cc5f60cd8770fd3453cd506edf4d48c2))


### Tests

* **e2e:** the document drawer replaces the document page ([c19a0e7](https://github.com/readur/readur/commit/c19a0e7b800e0ef62d379bda1e12e40daec987a4))
* **e2e:** theme colours from the current palette; folders live under Watched folders ([ce2425f](https://github.com/readur/readur/commit/ce2425f541870e2bdefc8f33d0489a841200a878))
* **intake:** wait for the connection drawer to close after a delete (history step) ([022a1a1](https://github.com/readur/readur/commit/022a1a13d352621e4e5acc7f7ad18b77565e5735))
* **ui:** enforce tokens-only primitive stylesheets ([3aeccfa](https://github.com/readur/readur/commit/3aeccfac7f0d220442804bd65a2c86b4a45db36d))


### Continuous Integration

* auto-merge 0.x Renovate updates once CI passes ([16a3271](https://github.com/readur/readur/commit/16a32718fac62eeb070b40d2fe105b7632f4f54f))
* keep major Renovate updates as open PRs ([b1bd8b1](https://github.com/readur/readur/commit/b1bd8b19a05a475c52ecc6d47408c85cee6ac2bf))
* manage versions and releases with release-please ([1356622](https://github.com/readur/readur/commit/13566226e17638d875a9c500f87ed0a12b254d4c))
* manage versions and releases with release-please ([9207179](https://github.com/readur/readur/commit/920717997ebdfa9103dc8440fc6db4c39a9f9be8))
* pass the tag to the version check through an env var ([7927fd8](https://github.com/readur/readur/commit/7927fd87653876fa03c10d60aee1f0ae725d0920))
* stop Renovate rebases and superseded runs from flooding the queue ([04c982d](https://github.com/readur/readur/commit/04c982d55df4014c2238c0deb4876d8d7efce332))
* stop Renovate rebases and superseded runs from flooding the queue ([a509a23](https://github.com/readur/readur/commit/a509a2370cb4e88c6902f4bf0cfaac281e1ef716))


### Miscellaneous Chores

* **github-action:** update action dtolnay/rust-toolchain (6bed076 → 89b1218) ([#922](https://github.com/readur/readur/issues/922)) ([e548430](https://github.com/readur/readur/commit/e5484301b9700bcb73e3e34b90ce66a891d410ed))
* **github-action:** update action dtolnay/rust-toolchain (89b1218 → 686976e) ([#944](https://github.com/readur/readur/issues/944)) ([a13cde4](https://github.com/readur/readur/commit/a13cde4f69a0605cee9852fdc5dcf10aa6fc972d))
* **github-action:** update action github/codeql-action (v4.38.2 → v4.38.3) ([#953](https://github.com/readur/readur/issues/953)) ([1021062](https://github.com/readur/readur/commit/1021062db7183b08d2b43bc90054857360351d02))
* **github-action:** update action int128/diff-action (v2.40.0 → v2.41.0) ([#933](https://github.com/readur/readur/issues/933)) ([0492bd6](https://github.com/readur/readur/commit/0492bd62c295db52b186bd1660ab7235791eba93))
* **github-action:** update action jdx/mise-action (v5.0.0 → v5.0.1) ([#927](https://github.com/readur/readur/issues/927)) ([195fe64](https://github.com/readur/readur/commit/195fe649ffd7fc55324878b699d375d45025d3c5))
* **github-action:** update action jdx/mise-action (v5.0.1 → v5.1.0) ([#937](https://github.com/readur/readur/issues/937)) ([e488366](https://github.com/readur/readur/commit/e4883663a0ef4940cdca2f1c9fc578c039834ca4))
* **github-action:** update action jdx/mise-action (v5.1.0 → v5.1.1) ([#938](https://github.com/readur/readur/issues/938)) ([a4e619a](https://github.com/readur/readur/commit/a4e619a9cad271f973c4d9d00ed6b85f6cbda55b))
* ignore Superpowers planning docs (docs/superpowers/) ([b6b5871](https://github.com/readur/readur/commit/b6b58711e0159399017b8bc678d8ec42a6baddd9))
* **mise:** update tool lefthook (2.1.14 → 2.1.15) ([#924](https://github.com/readur/readur/issues/924)) ([f33f2fb](https://github.com/readur/readur/commit/f33f2fbb728587d5cb53ae5c5348f435df9ebd28))
* **mise:** update tool lefthook (2.1.15 → 2.1.16) ([#929](https://github.com/readur/readur/issues/929)) ([48caac0](https://github.com/readur/readur/commit/48caac06c14bdda052cc8ef062e8ea86f7227c53))
* **mise:** update tool lefthook (2.1.16 → 2.1.17) ([#942](https://github.com/readur/readur/issues/942)) ([2983477](https://github.com/readur/readur/commit/2983477864da5740e037909e1419b9f3d09defa8))
* **mise:** update tool lefthook (2.1.17 → 2.2.0) ([#948](https://github.com/readur/readur/issues/948)) ([e234882](https://github.com/readur/readur/commit/e2348821926b6d745af9f69bc5bdf23fa4e0393d))
* **mise:** update tool lefthook (2.2.0 → 2.2.1) ([#952](https://github.com/readur/readur/issues/952)) ([8a27786](https://github.com/readur/readur/commit/8a27786976c9b02422d97ad021e4d9642d329747))
* **mise:** update tool oxfmt (0.71.0 → 0.72.0) ([#943](https://github.com/readur/readur/issues/943)) ([661fad8](https://github.com/readur/readur/commit/661fad8af761494ec4e9a9b2a9a2857e6f189048))
* **mise:** update tool rust (1.98.1 → 1.99.0) ([#928](https://github.com/readur/readur/issues/928)) ([c54a49c](https://github.com/readur/readur/commit/c54a49c47110def0ff888651b137b46ede16d97d))
