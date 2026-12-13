# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [3.20.0](https://github.com/hawk90/revue/compare/v3.19.0...v3.20.0) (2026-12-11)


### Features

* **dom:** copy checked and selected from widget meta so :checked and :selected match ([#1825](https://github.com/hawk90/revue/issues/1825)) ([59da03f](https://github.com/hawk90/revue/commit/59da03f99aa4a954888db0e680bd04dffdaa8f0a)), closes [#1757](https://github.com/hawk90/revue/issues/1757)
* **testing:** add AsyncPilot::run_with and Pilot::run_async_with whose future borrows the pilot ([#1788](https://github.com/hawk90/revue/issues/1788)) ([4c01724](https://github.com/hawk90/revue/commit/4c01724dd4075fb2c76dd831ea6d0488cd2d7969)), closes [#1744](https://github.com/hawk90/revue/issues/1744)


### Bug Fixes

* **animation:** time iterations from a fixed start, and let groups drive their animations ([#1912](https://github.com/hawk90/revue/issues/1912)) ([1f8f559](https://github.com/hawk90/revue/commit/1f8f5592b9a86316ba0c7ef27ecf1baf898cedad)), closes [#1889](https://github.com/hawk90/revue/issues/1889) [#1890](https://github.com/hawk90/revue/issues/1890) [#1891](https://github.com/hawk90/revue/issues/1891) [#1894](https://github.com/hawk90/revue/issues/1894)
* cycle_theme follows set_theme, profiler keeps the open frame, devtools docs match the flag ([#1773](https://github.com/hawk90/revue/issues/1773)) ([fc446f1](https://github.com/hawk90/revue/commit/fc446f17dc289de14f434e2a175b6beb9e836aee))
* **dom:** a repeated element id keeps every node, and get_by_id finds the first ([#1918](https://github.com/hawk90/revue/issues/1918)) ([150a502](https://github.com/hawk90/revue/commit/150a5028c43b745a75615e812f2722e48dcda58f)), closes [#1902](https://github.com/hawk90/revue/issues/1902)
* **dom:** match attribute selectors the same way for every attribute ([#1917](https://github.com/hawk90/revue/issues/1917)) ([6e269cf](https://github.com/hawk90/revue/commit/6e269cf8c5b794f827af10d54a9e1d23acb47fd6)), closes [#1898](https://github.com/hawk90/revue/issues/1898) [#1899](https://github.com/hawk90/revue/issues/1899) [#1900](https://github.com/hawk90/revue/issues/1900)
* **dom:** reject unclosed brackets and nth arguments, and glued type selectors ([#1914](https://github.com/hawk90/revue/issues/1914)) ([7d0d9d3](https://github.com/hawk90/revue/commit/7d0d9d324b014da79c69d6ac533927892fdef73c)), closes [#1901](https://github.com/hawk90/revue/issues/1901) [#1906](https://github.com/hawk90/revue/issues/1906)
* every built-in animation follows reduced motion, also once it is running ([#1830](https://github.com/hawk90/revue/issues/1830)) ([773b5bc](https://github.com/hawk90/revue/commit/773b5bc30b762af37412d13876ca5a354fa6c46a)), closes [#1760](https://github.com/hawk90/revue/issues/1760)
* gradient box fill and directions, nested ui! children and lowercase text! colors ([#1823](https://github.com/hawk90/revue/issues/1823)) ([22848c4](https://github.com/hawk90/revue/commit/22848c4d45c63d5e625a5b36c1e5da133831e18f))
* **grid:** items end at their last track instead of covering the gap after it ([#1832](https://github.com/hawk90/revue/issues/1832)) ([30ee467](https://github.com/hawk90/revue/commit/30ee467bd884dcbeea59b79f75e4a6d683ba82bc)), closes [#881](https://github.com/hawk90/revue/issues/881)
* **render:** the terminal writes a hyperlink or escape-sequence cell again only when it changed ([#1831](https://github.com/hawk90/revue/issues/1831)) ([1ad4d96](https://github.com/hawk90/revue/commit/1ad4d96d947e6b7566ee2a8ee00020fafef37be5)), closes [#1761](https://github.com/hawk90/revue/issues/1761)
* **style:** drop values that do not parse, keep comments and color alpha ([#1908](https://github.com/hawk90/revue/issues/1908)) ([9bd34da](https://github.com/hawk90/revue/commit/9bd34da2ca31ab914842e61cb132fce1f0d8b1ea)), closes [#1884](https://github.com/hawk90/revue/issues/1884) [#1885](https://github.com/hawk90/revue/issues/1885) [#1886](https://github.com/hawk90/revue/issues/1886) [#1893](https://github.com/hawk90/revue/issues/1893)
* **style:** high-contrast themes paint the focused widget in the focus color ([#1827](https://github.com/hawk90/revue/issues/1827)) ([1c13b55](https://github.com/hawk90/revue/commit/1c13b55de93731657c9e04d2ae4de548c1f6137a)), closes [#1758](https://github.com/hawk90/revue/issues/1758)
* **style:** keep every property the child sets in with_inheritance ([#1909](https://github.com/hawk90/revue/issues/1909)) ([7d23f3c](https://github.com/hawk90/revue/commit/7d23f3c5a0f4196b803a85b51f8cf70ffac30f0a)), closes [#1887](https://github.com/hawk90/revue/issues/1887)
* **testing:** append CI step summaries, real WCAG contrast and deterministic focus order in A11yTestRunner ([#1772](https://github.com/hawk90/revue/issues/1772)) ([f86335c](https://github.com/hawk90/revue/commit/f86335c48207cd3f4d685518893dcfa50c5b3c19))
* **text:** deprecate CharWidthTable and its TerminalType, which rendering never reads ([#1829](https://github.com/hawk90/revue/issues/1829)) ([d69b919](https://github.com/hawk90/revue/commit/d69b919047452dfcad849adc431fb2de583a3718)), closes [#1759](https://github.com/hawk90/revue/issues/1759)
* **theme:** cycling into the other kind starts at its first theme ([#1913](https://github.com/hawk90/revue/issues/1913)) ([ea1644c](https://github.com/hawk90/revue/commit/ea1644ca14b5e3541a69f7f92a4b1cb0aeff76ee)), closes [#1892](https://github.com/hawk90/revue/issues/1892)

## [3.19.0](https://github.com/hawk90/revue/compare/v3.18.0...v3.19.0) (2026-12-07)


### Features

* **validation:** one validator set in revue::validation, FormFieldBuilder::rule, old sets deprecated ([#1721](https://github.com/hawk90/revue/issues/1721)) ([e8d944c](https://github.com/hawk90/revue/commit/e8d944c6604938c9c57677721ab93ea79a88c8c3))


### Bug Fixes

* **deps:** update non-major dependencies ([#1728](https://github.com/hawk90/revue/issues/1728)) ([8e5d195](https://github.com/hawk90/revue/commit/8e5d195d6b83ab81e3968c6b015cbf624792f435))
* **hot-reload:** watch with notify 9 in HotReload and revue dev, document watch's real validation error ([#1754](https://github.com/hawk90/revue/issues/1754)) ([8483d00](https://github.com/hawk90/revue/commit/8483d00482bf3b8bb5d4382e3c556dc72905a4cd))
* percent precise ends, log viewer source ellipsis, profiler ranked fields, datagrid scroll after sort ([#1735](https://github.com/hawk90/revue/issues/1735)) ([ab549bb](https://github.com/hawk90/revue/commit/ab549bbe8e83b8ebef6acef0f0270a718a9fba51))
* profiler and log viewer fields fit a narrow area without cutting numbers ([#1743](https://github.com/hawk90/revue/issues/1743)) ([2d6e0b0](https://github.com/hawk90/revue/commit/2d6e0b08c9cba7784188c1b510503cd2bb0411e1))
* **validation:** url validators reject whitespace and need a host, accept localhost and any scheme case; compiled form module examples ([#1755](https://github.com/hawk90/revue/issues/1755)) ([b670a44](https://github.com/hawk90/revue/commit/b670a44b191317e1db0ab6f1c27b011400c53e7c))

## [3.18.0](https://github.com/hawk90/revue/compare/v3.17.0...v3.18.0) (2026-12-01)


### Features

* **candlechart:** shared plot frame for CandleChart, pan and zoom, Chart default frame parts ([#1698](https://github.com/hawk90/revue/issues/1698)) ([db1dcf7](https://github.com/hawk90/revue/commit/db1dcf720a393f580330ce151f918be9936e4b8e))
* **chart:** grid lines in their grid style on every chart, a label color for the horizontal legend, no waveline column for a non-finite sample ([#1727](https://github.com/hawk90/revue/issues/1727)) ([88e62b1](https://github.com/hawk90/revue/commit/88e62b13d1c5cf625a8bad0f148fdd0ca6ca1513))
* datagrid edit API and kept selection, late plugin styles, AppConfig::load_validated, AsyncTask::detach, revue color palette, selector attribute Display ([#1718](https://github.com/hawk90/revue/issues/1718)) ([54a3fbf](https://github.com/hawk90/revue/commit/54a3fbf834b8dcaa1aadf4f06a2c35ff86aff21b))


### Bug Fixes

* **chart:** move Chart and BoxPlot onto the shared plot frame ([#1686](https://github.com/hawk90/revue/issues/1686)) ([bedfe7b](https://github.com/hawk90/revue/commit/bedfe7b16fe6a6f0a3e9208b481b521f6bffb8b2))
* **chart:** nice tick values, one row convention for Chart, candle grid and header, streamline x labels, heatmap labels and legend range, exploded pie labels ([#1710](https://github.com/hawk90/revue/issues/1710)) ([982025e](https://github.com/hawk90/revue/commit/982025ea29578213a06ead07a829e81d5fdc16bf))
* **chart:** number labels by the number-fit rule ([#1697](https://github.com/hawk90/revue/issues/1697)) ([793b539](https://github.com/hawk90/revue/commit/793b5390a32b2b187ce1174e1ed8d4ba22d437dd))
* **chart:** pie labels in the area, numbers formatted together, bar values in free cells, names cut with an ellipsis ([#1701](https://github.com/hawk90/revue/issues/1701)) ([5c11163](https://github.com/hawk90/revue/commit/5c11163bc6655a3398f3b31be7e77e8c80768a25))
* **chart:** shared plot model for ScatterChart and Histogram ([#1658](https://github.com/hawk90/revue/issues/1658)) ([f6ed47f](https://github.com/hawk90/revue/commit/f6ed47fafc721a284698e6c4978175b3883b0ff2))
* **chart:** spread vertical bar and box plot names over free label-row cells ([#1702](https://github.com/hawk90/revue/issues/1702)) ([0e84fd0](https://github.com/hawk90/revue/commit/0e84fd092162a351108b1b20faa4ec14d04e5713))
* **chart:** zero without a unit, pie beside its legend, timeseries baseline, candle price ticks, x grid under every label, y title column ([#1726](https://github.com/hawk90/revue/issues/1726)) ([0151547](https://github.com/hawk90/revue/commit/0151547279b87436b125395aae1e683f4bf1a98f))
* **deps:** update non-major dependencies ([#1654](https://github.com/hawk90/revue/issues/1654)) ([121a475](https://github.com/hawk90/revue/commit/121a4757945050094a15819e39b0d4302a6d92db))
* draw Chart scatter points without a marker and keep a filled TimeSeries line over its fill ([#1656](https://github.com/hawk90/revue/issues/1656)) ([955b4bc](https://github.com/hawk90/revue/commit/955b4bcb2824c20903dea93e97f00d438d134367))
* number-fit rule in percent labels, sizes, gutters, timestamps and cut numbers ([#1716](https://github.com/hawk90/revue/issues/1716)) ([30e0edf](https://github.com/hawk90/revue/commit/30e0edf826d04e7981bddf052efa0ebbe68fb365))
* pie percent shares, heatmap value columns, boxplot grid and legend, :not() state caching, waveline hanging tips, timeseries draw passes, streamline and pie backgrounds ([#1688](https://github.com/hawk90/revue/issues/1688)) ([32f0b61](https://github.com/hawk90/revue/commit/32f0b61746b59426c233edca619d7e7eae88b73d))
* shared number-fit functions, format_number_short unit carry, Custom axis format float noise ([#1679](https://github.com/hawk90/revue/issues/1679)) ([81d9f27](https://github.com/hawk90/revue/commit/81d9f27e537204f0e0a4e11a91113b46bdf2535a))
* timeseries on the shared plot frame, pie non-positive slices, waveline bar tips, heatmap line building ([#1687](https://github.com/hawk90/revue/issues/1687)) ([329c093](https://github.com/hawk90/revue/commit/329c093786b9706fad68fd72f2a11295abccc5fb))
* waveline baseline scale, streamline bands between points, pie NaN slices and start angle, heatmap legend and contribution bounds ([#1657](https://github.com/hawk90/revue/issues/1657)) ([016c501](https://github.com/hawk90/revue/commit/016c5018dc6d670f589719efcd5d77dcc027e3ae))

## [3.17.0](https://github.com/hawk90/revue/compare/v3.16.0...v3.17.0) (2026-11-28)


### Features

* **api:** name ImageFormat and LoggedAnnouncement ([#1200](https://github.com/hawk90/revue/issues/1200)) ([ce5158e](https://github.com/hawk90/revue/commit/ce5158ed15aaace55fa416b5702b3b6b635fcb78))
* **testing:** a mock clock fixes the time of day and its time zone ([#1533](https://github.com/hawk90/revue/issues/1533), [#1569](https://github.com/hawk90/revue/issues/1569)) ([8cf2177](https://github.com/hawk90/revue/commit/8cf2177742c85eb44023c4b96019d95b8e94eaf1))
* **testing:** HeadlessRun runs a program's own main against a buffer and scripted events, says whether the app quit, and can advance a mock clock per tick ([#1165](https://github.com/hawk90/revue/issues/1165)) ([6d4cc9c](https://github.com/hawk90/revue/commit/6d4cc9cb158524fb5e7bdbc2fbb09c1a2ecef16b))
* **widget:** diff viewer pairs alike lines into modified lines and draws their changed words ([#1202](https://github.com/hawk90/revue/issues/1202)) ([ce5158e](https://github.com/hawk90/revue/commit/ce5158ed15aaace55fa416b5702b3b6b635fcb78))
* **widget:** option list handles its navigation and selection keys ([#1205](https://github.com/hawk90/revue/issues/1205)) ([1e9b5bf](https://github.com/hawk90/revue/commit/1e9b5bf34e3530e26c9e90b28c8d6765487b92a8))


### Bug Fixes

* a virtual list item height of 0, column counts past 65535, the profiler separator, shorten_path edges, and quiet reaped screen reader commands ([#1560](https://github.com/hawk90/revue/issues/1560)) ([a967e2c](https://github.com/hawk90/revue/commit/a967e2c83ee3d1898513869454489152c76802cc))
* browser openers get null stdio and are reaped, devtools overlays draw whole cells, and the screen reader backend is deprecated ([#1570](https://github.com/hawk90/revue/issues/1570)) ([cad8090](https://github.com/hawk90/revue/commit/cad8090ab25e915dbf230ede13777b38da69e74e))
* **chart:** mark left-out box plot groups and bar chart bars with an ellipsis ([#1546](https://github.com/hawk90/revue/issues/1546), [#1579](https://github.com/hawk90/revue/issues/1579)) ([ce5158e](https://github.com/hawk90/revue/commit/ce5158ed15aaace55fa416b5702b3b6b635fcb78))
* **css:** a selector with garbage after a part is invalid and its rule never applies ([#1637](https://github.com/hawk90/revue/issues/1637)) ([6d4cc9c](https://github.com/hawk90/revue/commit/6d4cc9cb158524fb5e7bdbc2fbb09c1a2ecef16b))
* datagrid display order for a partial column_order, scroll and edit background; wait for the crates.io index before publishing revue; CLI install docs ([#1572](https://github.com/hawk90/revue/issues/1572)) ([84d79c8](https://github.com/hawk90/revue/commit/84d79c8b137788b7d730c9a155ac6d88ff32b310))
* **datagrid:** columns follow the display order everywhere, and row_height paints every line ([#1547](https://github.com/hawk90/revue/issues/1547)) ([637496b](https://github.com/hawk90/revue/commit/637496bec760f2319726fb82e938af685f51c2d0))
* **event:** custom event stamps read utils::clock ([#1576](https://github.com/hawk90/revue/issues/1576)) ([ab1bb76](https://github.com/hawk90/revue/commit/ab1bb768b74ab42916978806a69f3ff378422915))
* **examples:** every example quits on the key it lists, through the app ([#1632](https://github.com/hawk90/revue/issues/1632), [#1639](https://github.com/hawk90/revue/issues/1639)) ([6d4cc9c](https://github.com/hawk90/revue/commit/6d4cc9cb158524fb5e7bdbc2fbb09c1a2ecef16b))
* **examples:** status_indicator pulses on utils::clock ([#1640](https://github.com/hawk90/revue/issues/1640)) ([6d4cc9c](https://github.com/hawk90/revue/commit/6d4cc9cb158524fb5e7bdbc2fbb09c1a2ecef16b))
* left-out and truncation markers are one … cell, and truncate_start at 0 is empty ([#1599](https://github.com/hawk90/revue/issues/1599), [#1610](https://github.com/hawk90/revue/issues/1610), [#1611](https://github.com/hawk90/revue/issues/1611), [#1613](https://github.com/hawk90/revue/issues/1613)) ([ab1bb76](https://github.com/hawk90/revue/commit/ab1bb768b74ab42916978806a69f3ff378422915))
* palette, search bar and status bar layout and backgrounds, sidebar header color, unclosed :not(, and the catalog picker path ([#1652](https://github.com/hawk90/revue/issues/1652)) ([8c83488](https://github.com/hawk90/revue/commit/8c83488694064f61d0ed1f7779cfda68f273b55c))
* **procmon:** list settings apply at once, a 7-digit pid keeps its gap, status is clipped like its header, no NaN memory share ([#1549](https://github.com/hawk90/revue/issues/1549)) ([e6e9d67](https://github.com/hawk90/revue/commit/e6e9d675767d58dbbc5e63f79fd55fbb7a90c9a7))
* **testing:** ci group markers do not panic before 1970, and the ci report skips nameless diff paths ([#1575](https://github.com/hawk90/revue/issues/1575), [#1584](https://github.com/hawk90/revue/issues/1584)) ([ce5158e](https://github.com/hawk90/revue/commit/ce5158ed15aaace55fa416b5702b3b6b635fcb78))
* **utils:** fps counter measures the frames of its window, and shorten_path and the profiler reports measure in terminal columns ([#1543](https://github.com/hawk90/revue/issues/1543)) ([3777b33](https://github.com/hawk90/revue/commit/3777b336125201facb3d3933f7ea422e97a9de4d))
* **utils:** reveal_in_finder on Linux opens the current directory for a bare file name ([#1590](https://github.com/hawk90/revue/issues/1590)) ([70dcea1](https://github.com/hawk90/revue/commit/70dcea1200d037a74feef807946081de56b79f23))
* **widget:** a toast is cut to its space with … ([#1566](https://github.com/hawk90/revue/issues/1566)) ([ab1bb76](https://github.com/hawk90/revue/commit/ab1bb768b74ab42916978806a69f3ff378422915))
* **widget:** a vertical divider and a dot status indicator draw the label they are given ([#1528](https://github.com/hawk90/revue/issues/1528)) ([ce5158e](https://github.com/hawk90/revue/commit/ce5158ed15aaace55fa416b5702b3b6b635fcb78))
* **widget:** an empty time series near 1970 ends its hour at zero ([8cf2177](https://github.com/hawk90/revue/commit/8cf2177742c85eb44023c4b96019d95b8e94eaf1))
* **widget:** breadcrumb keeps the last item whole when collapsing ([#1601](https://github.com/hawk90/revue/issues/1601)) ([ab1bb76](https://github.com/hawk90/revue/commit/ab1bb768b74ab42916978806a69f3ff378422915))
* **widget:** breadcrumb marks collapsed items with one ellipsis cell ([#1581](https://github.com/hawk90/revue/issues/1581)) ([ce5158e](https://github.com/hawk90/revue/commit/ce5158ed15aaace55fa416b5702b3b6b635fcb78))
* **widget:** calendar draws a month only in the room its setup takes ([#998](https://github.com/hawk90/revue/issues/998)) ([1e9b5bf](https://github.com/hawk90/revue/commit/1e9b5bf34e3530e26c9e90b28c8d6765487b92a8))
* **widget:** chart legend and label widths near 65535 ([#1571](https://github.com/hawk90/revue/issues/1571), [#1587](https://github.com/hawk90/revue/issues/1587)) ([ce5158e](https://github.com/hawk90/revue/commit/ce5158ed15aaace55fa416b5702b3b6b635fcb78))
* **widget:** chart y label columns fit their labels in every chart, and crowded or huge tick counts draw one label per cell ([#1606](https://github.com/hawk90/revue/issues/1606), [#1614](https://github.com/hawk90/revue/issues/1614), [#1615](https://github.com/hawk90/revue/issues/1615), [#1616](https://github.com/hawk90/revue/issues/1616)) ([ab1bb76](https://github.com/hawk90/revue/commit/ab1bb768b74ab42916978806a69f3ff378422915))
* **widget:** datagrid and resizable resize past 32767 without wrapping ([#1595](https://github.com/hawk90/revue/issues/1595)) ([ce5158e](https://github.com/hawk90/revue/commit/ce5158ed15aaace55fa416b5702b3b6b635fcb78))
* **widget:** datagrid column widths follow the CSS min/max rule and hand on space a capped column cannot take ([#1537](https://github.com/hawk90/revue/issues/1537), [#1594](https://github.com/hawk90/revue/issues/1594)) ([ce5158e](https://github.com/hawk90/revue/commit/ce5158ed15aaace55fa416b5702b3b6b635fcb78))
* **widget:** datagrid footer Count is the number of shown rows ([#1538](https://github.com/hawk90/revue/issues/1538)) ([ce5158e](https://github.com/hawk90/revue/commit/ce5158ed15aaace55fa416b5702b3b6b635fcb78))
* **widget:** date time picker draws the cursor, selected day and active field backgrounds ([#1573](https://github.com/hawk90/revue/issues/1573)) ([ce5158e](https://github.com/hawk90/revue/commit/ce5158ed15aaace55fa416b5702b3b6b635fcb78))
* **widget:** debug_overlay panel clears what the view under it drew, and diff viewer docs say what it draws ([#1558](https://github.com/hawk90/revue/issues/1558)) ([8e79a71](https://github.com/hawk90/revue/commit/8e79a714cfd786861604914ea970554ac4716d7c))
* **widget:** diff viewer joins a blank between two changed words into the change ([#1593](https://github.com/hawk90/revue/issues/1593)) ([ab1bb76](https://github.com/hawk90/revue/commit/ab1bb768b74ab42916978806a69f3ff378422915))
* **widget:** diff viewer numbers past four digits, log viewer load limit, option list disabled ends, and sizes near 65535 ([#1562](https://github.com/hawk90/revue/issues/1562)) ([bfecec5](https://github.com/hawk90/revue/commit/bfecec5447a80df474c267ffd58ab91a0473c1e9))
* **widget:** divider treats an empty label as no label ([#1588](https://github.com/hawk90/revue/issues/1588)) ([ab1bb76](https://github.com/hawk90/revue/commit/ab1bb768b74ab42916978806a69f3ff378422915))
* **widget:** draw_char writes a wide glyph only where both halves fit ([#1619](https://github.com/hawk90/revue/issues/1619)) ([725ebfa](https://github.com/hawk90/revue/commit/725ebfa8b5f5e7fe6f5fc493d8575535b3128c63))
* **widget:** gauge arc cuts its inside label to the arc ([#1605](https://github.com/hawk90/revue/issues/1605)) ([ab1bb76](https://github.com/hawk90/revue/commit/ab1bb768b74ab42916978806a69f3ff378422915))
* **widget:** gauge battery, thermometer and circle fit a too-small area ([#1626](https://github.com/hawk90/revue/issues/1626)) ([6d4cc9c](https://github.com/hawk90/revue/commit/6d4cc9cb158524fb5e7bdbc2fbb09c1a2ecef16b))
* **widget:** list skips zero-width chars ([#1621](https://github.com/hawk90/revue/issues/1621)) ([725ebfa](https://github.com/hawk90/revue/commit/725ebfa8b5f5e7fe6f5fc493d8575535b3128c63))
* **widget:** log viewer numbers each pushed line after the last, and widens the number column for long numbers ([#976](https://github.com/hawk90/revue/issues/976)) ([1e9b5bf](https://github.com/hawk90/revue/commit/1e9b5bf34e3530e26c9e90b28c8d6765487b92a8))
* **widget:** multiselect shows as many tags as fit ([#1608](https://github.com/hawk90/revue/issues/1608)) ([ab1bb76](https://github.com/hawk90/revue/commit/ab1bb768b74ab42916978806a69f3ff378422915))
* **widget:** piechart places slice cells in i32 ([#1598](https://github.com/hawk90/revue/issues/1598)) ([ab1bb76](https://github.com/hawk90/revue/commit/ab1bb768b74ab42916978806a69f3ff378422915))
* **widget:** procmon's PID column is as wide as the widest listed PID ([#1545](https://github.com/hawk90/revue/issues/1545)) ([ab1bb76](https://github.com/hawk90/revue/commit/ab1bb768b74ab42916978806a69f3ff378422915))
* **widget:** richlog keeps its selection after a late min_level and paints bg over its whole area ([#1542](https://github.com/hawk90/revue/issues/1542)) ([1edce34](https://github.com/hawk90/revue/commit/1edce3456935788acebe1f4d6aeafd9df3a5f667))
* **widget:** scatter chart and histogram labels sit on their chart cells, cut to their slot, counts each once ([#1622](https://github.com/hawk90/revue/issues/1622), [#1623](https://github.com/hawk90/revue/issues/1623), [#1624](https://github.com/hawk90/revue/issues/1624)) ([725ebfa](https://github.com/hawk90/revue/commit/725ebfa8b5f5e7fe6f5fc493d8575535b3128c63))
* **widget:** sidebar, status bar, menus, search bar, command palette and code editor take the stylesheet background ([#1636](https://github.com/hawk90/revue/issues/1636)) ([6d4cc9c](https://github.com/hawk90/revue/commit/6d4cc9cb158524fb5e7bdbc2fbb09c1a2ecef16b))
* **widget:** text wider than 65535 columns is measured as 65535 everywhere, not cut to 16 bits ([#1596](https://github.com/hawk90/revue/issues/1596), [#1607](https://github.com/hawk90/revue/issues/1607)) ([ab1bb76](https://github.com/hawk90/revue/commit/ab1bb768b74ab42916978806a69f3ff378422915))
* **widget:** the gauge arc shrinks to a narrow area ([#1618](https://github.com/hawk90/revue/issues/1618)) ([725ebfa](https://github.com/hawk90/revue/commit/725ebfa8b5f5e7fe6f5fc493d8575535b3128c63))
* **widget:** the terminal's command line gets its own row, and http client formats the Body view, drops stale errors and orders headers and params ([#1557](https://github.com/hawk90/revue/issues/1557)) ([d91a64b](https://github.com/hawk90/revue/commit/d91a64ba605f009a50c4641b59bdc1b8d5fdd381))
* **widget:** time series day and month labels are real UTC dates ([#1574](https://github.com/hawk90/revue/issues/1574)) ([ce5158e](https://github.com/hawk90/revue/commit/ce5158ed15aaace55fa416b5702b3b6b635fcb78))
* **widget:** tooltip and chart legend sizes near 65535 and in terminal columns, and clipped legends fill every row ([#1585](https://github.com/hawk90/revue/issues/1585)) ([c435eae](https://github.com/hawk90/revue/commit/c435eae91f430b6211b2acfe18d18982eaba1fce))
* **widget:** vertical bar chart values are cut to their bar ([#1586](https://github.com/hawk90/revue/issues/1586)) ([ce5158e](https://github.com/hawk90/revue/commit/ce5158ed15aaace55fa416b5702b3b6b635fcb78))
* **widget:** wide glyphs keep their style on both halves everywhere ([#1600](https://github.com/hawk90/revue/issues/1600), [#1609](https://github.com/hawk90/revue/issues/1609)) ([ab1bb76](https://github.com/hawk90/revue/commit/ab1bb768b74ab42916978806a69f3ff378422915))
* **widget:** widget_type drops generics and matches the CSS type name ([#1638](https://github.com/hawk90/revue/issues/1638)) ([6d4cc9c](https://github.com/hawk90/revue/commit/6d4cc9cb158524fb5e7bdbc2fbb09c1a2ecef16b))
* **widget:** width sums past 65535 in select, multiselect, side border titles and the sidebar badge saturate ([#1617](https://github.com/hawk90/revue/issues/1617)) ([725ebfa](https://github.com/hawk90/revue/commit/725ebfa8b5f5e7fe6f5fc493d8575535b3128c63))
* zero divisors in sortable list, paged data and u16 counts, the timer's precise hours, and time-travel import position ([#1556](https://github.com/hawk90/revue/issues/1556)) ([75992cf](https://github.com/hawk90/revue/commit/75992cf4e5b4e26d81feb4923590436d3d5418b6))

## [3.16.0](https://github.com/hawk90/revue/compare/v3.15.0...v3.16.0) (2026-11-23)


### Features

* **widget:** a standalone scrollbar for a view the app scrolls itself ([#1524](https://github.com/hawk90/revue/issues/1524)) ([dbc8fb5](https://github.com/hawk90/revue/commit/dbc8fb5ddb74ff16f05b84f72e5c1120a193513a)), closes [#954](https://github.com/hawk90/revue/issues/954)
* **widget:** HttpClient hands its request to the app with take_request and complete, and ReqwestBackend sends it (http feature) ([77df10d](https://github.com/hawk90/revue/commit/77df10d5579940815c6e2389fc6a0d13e7fcec5a))


### Bug Fixes

* **deps:** drop unused dependencies and pass Rust 1.100 clippy ([#1484](https://github.com/hawk90/revue/issues/1484)) ([1e9584a](https://github.com/hawk90/revue/commit/1e9584a4655f8c4dfa51be207367fffb45b8ad05))
* **deps:** replace unmaintained chrono with jiff and update url, rustix and clipboard-win ([#1510](https://github.com/hawk90/revue/issues/1510)) ([47713b6](https://github.com/hawk90/revue/commit/47713b6bf41b500a37dae4b4369c0dc84bd931d3))
* **deps:** unicode-properties 0.1.5 gives CharWidthTable the Unicode 18 emoji ([#1491](https://github.com/hawk90/revue/issues/1491)) ([544d562](https://github.com/hawk90/revue/commit/544d562868e4819aabebfb81f7243b44060ea5d2))
* **deps:** update non-major dependencies ([#1483](https://github.com/hawk90/revue/issues/1483)) ([ab518bb](https://github.com/hawk90/revue/commit/ab518bb4be2e2744e9c89571ccc0c2055fadccd3))
* **deps:** update rust crate ureq to 3.5.2 ([#1499](https://github.com/hawk90/revue/issues/1499)) ([bcc9a15](https://github.com/hawk90/revue/commit/bcc9a158dccd7778e1a393468ec13cb816bf02ab))
* **layout:** flex, grid and splitter share space by weight with cumulative rounding, and a splitter divider moves only its two panes ([#1526](https://github.com/hawk90/revue/issues/1526)) ([8d2a33c](https://github.com/hawk90/revue/commit/8d2a33ca88c0e75ebd21f8eb434a253e010fac6f)), closes [#1514](https://github.com/hawk90/revue/issues/1514) [#885](https://github.com/hawk90/revue/issues/885)
* **widget:** a dismissible toast's message leaves the close mark its columns ([#1517](https://github.com/hawk90/revue/issues/1517)) ([a88b9bd](https://github.com/hawk90/revue/commit/a88b9bd9c033d18e53ba662d0ed8d590171378c9)), closes [#1380](https://github.com/hawk90/revue/issues/1380)
* **widget:** a minimal popover draws its title ([#1513](https://github.com/hawk90/revue/issues/1513)) ([5ac6f09](https://github.com/hawk90/revue/commit/5ac6f09f2577403122e16ad0aa134c4a4163c8db)), closes [#1046](https://github.com/hawk90/revue/issues/1046)
* **widget:** a modal's separator takes the border color, untitled modals keep no title rows, and a hidden modal handles no keys ([#1508](https://github.com/hawk90/revue/issues/1508)) ([7a7e0e3](https://github.com/hawk90/revue/commit/7a7e0e3b13147719119c037688fc542e9f290a67)), closes [#1060](https://github.com/hawk90/revue/issues/1060)
* **widget:** a notification center's keys select only the boxes it drew ([#1521](https://github.com/hawk90/revue/issues/1521)) ([12bfede](https://github.com/hawk90/revue/commit/12bfedee1f46c343950ef2c501d0761591746b20)), closes [#1516](https://github.com/hawk90/revue/issues/1516)
* **widget:** a notification's fresh timer is drawn full, its box fits a narrow area, and bottom stacks no longer overlap ([#1520](https://github.com/hawk90/revue/issues/1520)) ([9d11238](https://github.com/hawk90/revue/commit/9d112388e3c79d0638edb2ad6c99e1479b722b18)), closes [#1048](https://github.com/hawk90/revue/issues/1048)
* **widget:** a sidebar too short for its header and footer leaves the footer out ([#1512](https://github.com/hawk90/revue/issues/1512)) ([d2312ce](https://github.com/hawk90/revue/commit/d2312ce673c60421668d7f7474d940afca733426)), closes [#1500](https://github.com/hawk90/revue/issues/1500)
* **widget:** an accordion's border from the stylesheet insets its rows ([#1505](https://github.com/hawk90/revue/issues/1505)) ([64bf97e](https://github.com/hawk90/revue/commit/64bf97eef24dc82d7f599486d26324b1513be163)), closes [#883](https://github.com/hawk90/revue/issues/883) [#1504](https://github.com/hawk90/revue/issues/1504)
* **widget:** an alert draws each line of its message on its own row ([#1509](https://github.com/hawk90/revue/issues/1509)) ([3f1c92e](https://github.com/hawk90/revue/commit/3f1c92e24ef651cd4a18e45b4a5ea8ef82c0d2bc)), closes [#1061](https://github.com/hawk90/revue/issues/1061)
* **widget:** an empty state's icon is centered by its width, and the full variant's docs drop the border it never drew ([#1515](https://github.com/hawk90/revue/issues/1515)) ([427fa1c](https://github.com/hawk90/revue/commit/427fa1c31833071562abaf1aca546e8a2dca9cf0)), closes [#1070](https://github.com/hawk90/revue/issues/1070)
* **widget:** anchored boxes flip to the other side instead of covering their anchor ([#1497](https://github.com/hawk90/revue/issues/1497)) ([de931a1](https://github.com/hawk90/revue/commit/de931a106476cb2653d19609cc61b047fefa68c7)), closes [#1045](https://github.com/hawk90/revue/issues/1045) [#1053](https://github.com/hawk90/revue/issues/1053) [#1095](https://github.com/hawk90/revue/issues/1095)
* **widget:** bordered widgets draw their own parts inside the frame ([#1501](https://github.com/hawk90/revue/issues/1501)) ([24386dd](https://github.com/hawk90/revue/commit/24386dd796d3243d15292c1c71ee9e457303cc1a))
* **widget:** both menus draw and move through their items with one list, so a context menu shows item state and a menu bar dropdown fits its area ([#1522](https://github.com/hawk90/revue/issues/1522)) ([4650c61](https://github.com/hawk90/revue/commit/4650c61bd5bea44a0873ae0ab55d8469d8cd7d46)), closes [#1050](https://github.com/hawk90/revue/issues/1050) [#1051](https://github.com/hawk90/revue/issues/1051)
* **widget:** equal flex children in a stack differ by at most a cell ([#1519](https://github.com/hawk90/revue/issues/1519)) ([1a321c6](https://github.com/hawk90/revue/commit/1a321c686c1db710995efa5bbe2c4606a7c02ab2)), closes [#1379](https://github.com/hawk90/revue/issues/1379)
* **widget:** glyphs drawn on a band of background keep it ([#1503](https://github.com/hawk90/revue/issues/1503)) ([e29ba99](https://github.com/hawk90/revue/commit/e29ba99d5bf8b4eeee516ed53d641a1c6af021f0)), closes [#1039](https://github.com/hawk90/revue/issues/1039) [#1502](https://github.com/hawk90/revue/issues/1502) [#982](https://github.com/hawk90/revue/issues/982)
* **widget:** grid lines and track sums saturate instead of overflowing ([#1506](https://github.com/hawk90/revue/issues/1506)) ([f39af2c](https://github.com/hawk90/revue/commit/f39af2ce4f4629ade9bc4b882cd4fe3664986ad0)), closes [#1372](https://github.com/hawk90/revue/issues/1372)
* **widget:** HttpClient::send no longer shows a made-up 200 OK for any URL ([77df10d](https://github.com/hawk90/revue/commit/77df10d5579940815c6e2389fc6a0d13e7fcec5a))
* **widget:** pagination fits its pages to the row and keeps the current one ([#1507](https://github.com/hawk90/revue/issues/1507)) ([a1ecb7d](https://github.com/hawk90/revue/commit/a1ecb7dd41f467b9b56c40f8e5b6455c5e9dce18)), closes [#1371](https://github.com/hawk90/revue/issues/1371) [#1104](https://github.com/hawk90/revue/issues/1104)
* **widget:** splitter focus leaves a collapsed pane, and a snapping resizable steps to the next grid line ([#1523](https://github.com/hawk90/revue/issues/1523)) ([b494957](https://github.com/hawk90/revue/commit/b494957d50e4f689c280eee5cd4d5dbd015654b3)), closes [#885](https://github.com/hawk90/revue/issues/885)
* **widget:** untitled sidebar sections are divided from the non-empty section before them ([#1518](https://github.com/hawk90/revue/issues/1518)) ([55b6b79](https://github.com/hawk90/revue/commit/55b6b79e30096646a5172dddead1c954c0eded91)), closes [#1033](https://github.com/hawk90/revue/issues/1033)

## [3.15.0](https://github.com/hawk90/revue/compare/v3.14.0...v3.15.0) (2026-11-06)


### Deprecations and behavior changes

Deprecated in 3.15.0, for removal in 4.0:
* **event:** `ImeConfig`, `CompositionStyle`, and `ImeState::with_config`, `ImeState::config` and `ImeState::set_config` describe an IME display revue never draws. In a terminal, the input method draws the preedit and candidates at the terminal cursor ([#1463](https://github.com/hawk90/revue/issues/1463)).
* **utils:** `utils::wrap_text`; use `text::wrap_text`, which now gives the same rows ([#1478](https://github.com/hawk90/revue/issues/1478)).

Behavior that changed:
* **render:** the terminal cursor is shown at the focused field's caret, so an input method opens there. Before, it stayed hidden ([#1467](https://github.com/hawk90/revue/issues/1467)).
* **widget:** `Markdown` lays out at the width it is drawn at:
  * paragraphs, headings, list items, quotes and code blocks wrap ([#1471](https://github.com/hawk90/revue/issues/1471));
  * a table wider than its room shrinks its columns and wraps its cells ([#1477](https://github.com/hawk90/revue/issues/1477)).

  `lines` is still the layout with no width limit. Use `lines_at(width)` for the drawn rows. Blocks inside list items and quotes keep the item's indent and the quote bar, and an item nested in a numbered item lines up with its parent's text: 3 columns after `1. `, not 2 ([#1476](https://github.com/hawk90/revue/issues/1476)).
* **text, utils:** one word wrap for every wrapped text ([#1478](https://github.com/hawk90/revue/issues/1478)).
  * `utils::wrap_to_width` now:
    * keeps the spaces inside a row;
    * starts a new row at each `\n`;
    * keeps a character wider than the width.
  * In the `text` and `utils` wrapping functions:
    * empty text gives one empty row;
    * a width of 0 is taken as 1.
  * `TextWrapper::break_words(false)` keeps long words whole.
* **cli:**
  * `revue-cli` now shares revue's version, and `revue new` asks for `revue = "3.15"` ([#1464](https://github.com/hawk90/revue/issues/1464)).
  * `revue theme <name>` keeps an edited theme file unless given `--force` ([#1464](https://github.com/hawk90/revue/issues/1464)).
  * The repository's `templates/` directory is gone; `revue new` has the templates ([#1470](https://github.com/hawk90/revue/issues/1470)).

### Features

* **widget:** a widget of its own can put its caret with set_caret ([#1468](https://github.com/hawk90/revue/issues/1468)) ([3811fe6](https://github.com/hawk90/revue/commit/3811fe63ab4ab58695c2336978c3cc497108ea5c))


### Bug Fixes

* **cli:** one template set, built into revue new from revue-cli/templates ([#1470](https://github.com/hawk90/revue/issues/1470)) ([8344974](https://github.com/hawk90/revue/commit/83449747c67010cde1768c52046f4aaac3293dcd))
* **cli:** share revue's version, keep an edited theme, put docs in --output ([#1464](https://github.com/hawk90/revue/issues/1464)) ([9c564d4](https://github.com/hawk90/revue/commit/9c564d4ce79856472c49e6a263f3e2b8ac974172)), closes [#1212](https://github.com/hawk90/revue/issues/1212)
* **event:** deprecate ImeConfig and CompositionStyle, an IME display revue never draws ([#1463](https://github.com/hawk90/revue/issues/1463)) ([459e89a](https://github.com/hawk90/revue/commit/459e89abc714d7b3d18c608655e92b39bac16608)), closes [#846](https://github.com/hawk90/revue/issues/846)
* **render:** show the terminal cursor at the focused field's caret ([#1467](https://github.com/hawk90/revue/issues/1467)) ([64f3126](https://github.com/hawk90/revue/commit/64f3126dc7f58e97f2ad1fec92e407e13f4f60d2))
* **text:** one word wrap for every wrapped text ([#1478](https://github.com/hawk90/revue/issues/1478)) ([6915960](https://github.com/hawk90/revue/commit/69159606e0e6c627aa7a4f65f0cd8092fefba06f))
* **utils:** rows inserted at the view's top row keep it on top ([#1459](https://github.com/hawk90/revue/issues/1459)) ([65a9819](https://github.com/hawk90/revue/commit/65a98194287fb589f3e012ec2858ff1056ee826c)), closes [#1255](https://github.com/hawk90/revue/issues/1255)
* **widget:** a markdown table fits the width it is drawn at ([#1477](https://github.com/hawk90/revue/issues/1477)) ([34d4961](https://github.com/hawk90/revue/commit/34d49614e3918d0ddeb73378935b00dca6323b9a))
* **widget:** a password shorter than 8 characters is weak at most ([#1430](https://github.com/hawk90/revue/issues/1430)) ([f4ef98b](https://github.com/hawk90/revue/commit/f4ef98b709df11fb9082608e4fd0332e86f69216)), closes [#1073](https://github.com/hawk90/revue/issues/1073)
* **widget:** a time-only format puts the datetime picker in time mode ([#1432](https://github.com/hawk90/revue/issues/1432)) ([060e98a](https://github.com/hawk90/revue/commit/060e98a9264b972fd2217faa64102ba85a51076c)), closes [#890](https://github.com/hawk90/revue/issues/890)
* **widget:** aistream cursor shows when the text fills its row ([#1427](https://github.com/hawk90/revue/issues/1427)) ([8c3ec59](https://github.com/hawk90/revue/commit/8c3ec59a018d9ee11b7dee79fbbc82c3d9292590)), closes [#1102](https://github.com/hawk90/revue/issues/1102)
* **widget:** aistream types text appended after it caught up ([#1456](https://github.com/hawk90/revue/issues/1456)) ([a439297](https://github.com/hawk90/revue/commit/a439297af6c3d91b985bdba03c31057c58f21453)), closes [#891](https://github.com/hawk90/revue/issues/891)
* **widget:** code editor minimap marks keep their band; the find box fits a narrow editor ([#1441](https://github.com/hawk90/revue/issues/1441)) ([821273c](https://github.com/hawk90/revue/commit/821273c94deb137ea0b1ed5332dbaa2d652ebf0f)), closes [#1082](https://github.com/hawk90/revue/issues/1082)
* **widget:** color picker preview leaves the sliders; the palette rows match the keys ([#1438](https://github.com/hawk90/revue/issues/1438)) ([82c7a65](https://github.com/hawk90/revue/commit/82c7a65ccc335ca5a7553a52fdc6cb295fb1c822)), closes [#1020](https://github.com/hawk90/revue/issues/1020)
* **widget:** command palette draws its last row, keeps the placeholder's first letter, and fits a shortcut ([#1447](https://github.com/hawk90/revue/issues/1447)) ([03497f4](https://github.com/hawk90/revue/commit/03497f46c9b910cd7cc77f9608c5ee348a55756d)), closes [#1091](https://github.com/hawk90/revue/issues/1091) [#1289](https://github.com/hawk90/revue/issues/1289)
* **widget:** digits pad to one width, label the formatted value, and group only numbers ([#1449](https://github.com/hawk90/revue/issues/1449)) ([781cab7](https://github.com/hawk90/revue/commit/781cab725430f5697e0deb03d92325fc0ffa0839)), closes [#1066](https://github.com/hawk90/revue/issues/1066)
* **widget:** drop zone refuses types it does not accept, and a disabled one is no target ([#1435](https://github.com/hawk90/revue/issues/1435)) ([48c3ebe](https://github.com/hawk90/revue/commit/48c3ebe769aa5bd1e9bec10ff9713f44f78d5c6c)), closes [#1108](https://github.com/hawk90/revue/issues/1108)
* **widget:** editors draw a tab up to the next tab stop ([#1421](https://github.com/hawk90/revue/issues/1421)) ([b00d3dd](https://github.com/hawk90/revue/commit/b00d3dd1665292b694794a13ab39912084f63044)), closes [#1378](https://github.com/hawk90/revue/issues/1378)
* **widget:** file picker error can be named; the API check allows a re-export's path ([#1452](https://github.com/hawk90/revue/issues/1452)) ([e2524fe](https://github.com/hawk90/revue/commit/e2524fe0b14324e7aeb3d592c2c4419d89cd5400)), closes [#1445](https://github.com/hawk90/revue/issues/1445)
* **widget:** file picker keeps its directory canonical ([#1437](https://github.com/hawk90/revue/issues/1437)) ([5adf8ed](https://github.com/hawk90/revue/commit/5adf8ed572e2202940ef2871d710f4b00dd842b2)), closes [#1110](https://github.com/hawk90/revue/issues/1110)
* **widget:** file picker marks only in multi-select ([#1434](https://github.com/hawk90/revue/issues/1434)) ([7f7d3b1](https://github.com/hawk90/revue/commit/7f7d3b1e3741e990700d2bd6c5170d2e9198b022)), closes [#1112](https://github.com/hawk90/revue/issues/1112)
* **widget:** file picker rows fit the width, by columns ([#1425](https://github.com/hawk90/revue/issues/1425)) ([50b669b](https://github.com/hawk90/revue/commit/50b669b7963a09e59fa9dfbd4b8afb7af86fb024)), closes [#1111](https://github.com/hawk90/revue/issues/1111)
* **widget:** form has a title builder, and shows helper text in every error style ([#1433](https://github.com/hawk90/revue/issues/1433)) ([f87a869](https://github.com/hawk90/revue/commit/f87a8691c14d69cda254a1b13b49919931628419)), closes [#1211](https://github.com/hawk90/revue/issues/1211) [#1072](https://github.com/hawk90/revue/issues/1072)
* **widget:** json viewer accepts only valid JSON, decodes escapes, and finds every match ([#1448](https://github.com/hawk90/revue/issues/1448)) ([71aff29](https://github.com/hawk90/revue/commit/71aff29f6debe1a5fb6c15dcf88cdb6ca9917f95)), closes [#983](https://github.com/hawk90/revue/issues/983)
* **widget:** json viewer gives each member a path of its own ([#1453](https://github.com/hawk90/revue/issues/1453)) ([f670705](https://github.com/hawk90/revue/commit/f67070513be78c2ae6a1ebe9299608cc07cebb1e)), closes [#983](https://github.com/hawk90/revue/issues/983)
* **widget:** markdown blocks inside list items and quotes take their prefixes ([#1476](https://github.com/hawk90/revue/issues/1476)) ([bccf1d1](https://github.com/hawk90/revue/commit/bccf1d164363e5e97f085d4609867214bdbcf4d2))
* **widget:** markdown nested lists keep the outer list's numbers ([#1444](https://github.com/hawk90/revue/issues/1444)) ([e4c95c2](https://github.com/hawk90/revue/commit/e4c95c25c18fb72deb10817706c0b3a270e75c1c)), closes [#893](https://github.com/hawk90/revue/issues/893)
* **widget:** markdown presentation scrolls a tall slide ([#1446](https://github.com/hawk90/revue/issues/1446)) ([3d173ae](https://github.com/hawk90/revue/commit/3d173ae8f1ae5d3c7166653207ca4e0a470f1c83)), closes [#1256](https://github.com/hawk90/revue/issues/1256)
* **widget:** markdown wraps to the width it is drawn at ([#1471](https://github.com/hawk90/revue/issues/1471)) ([95259e3](https://github.com/hawk90/revue/commit/95259e3ef9e7731b9bf1c3e358c1f468e7ee8204))
* **widget:** multi-select placeholder stops before the arrow ([#1431](https://github.com/hawk90/revue/issues/1431)) ([ea92cdb](https://github.com/hawk90/revue/commit/ea92cdb17bde85276570d035e7b5117fa43ec03d)), closes [#1093](https://github.com/hawk90/revue/issues/1093)
* **widget:** number input keeps a wide prefix, a swapped range, its value on NaN and its precision ([#1428](https://github.com/hawk90/revue/issues/1428)) ([54d4ba6](https://github.com/hawk90/revue/commit/54d4ba631d984f04bc8524fa583694982e58ef48)), closes [#1016](https://github.com/hawk90/revue/issues/1016)
* **widget:** rich text editor shortcuts, markdown import and dialogs ([#1443](https://github.com/hawk90/revue/issues/1443)) ([4d680de](https://github.com/hawk90/revue/commit/4d680de954d2eabb10fa8ad73c3d20cec0903f2f)), closes [#1075](https://github.com/hawk90/revue/issues/1075) [#1076](https://github.com/hawk90/revue/issues/1076) [#1077](https://github.com/hawk90/revue/issues/1077)
* **widget:** slider ticks follow the track, and the value has one style ([#1422](https://github.com/hawk90/revue/issues/1422)) ([0e2138e](https://github.com/hawk90/revue/commit/0e2138e8f9bdb0cc3d2f847de924babed888c838)), closes [#1010](https://github.com/hawk90/revue/issues/1010)
* **widget:** slider tops out at the last step when max is off the grid ([#1451](https://github.com/hawk90/revue/issues/1451)) ([28d92ef](https://github.com/hawk90/revue/commit/28d92ef3daae2d7d9a4c67dff80af3d4e17a4803)), closes [#1012](https://github.com/hawk90/revue/issues/1012)
* **widget:** stepper steps that do not fit are cut with a marker, not run together ([#1439](https://github.com/hawk90/revue/issues/1439)) ([0b0223a](https://github.com/hawk90/revue/commit/0b0223a8152d849b928dd67f82186f70e1cb5e4c)), closes [#1028](https://github.com/hawk90/revue/issues/1028)
* **widget:** switch focus brackets stay off the switch; disabled dims it ([#1429](https://github.com/hawk90/revue/issues/1429)) ([9508007](https://github.com/hawk90/revue/commit/9508007f37ccd35cf567faac9c65ecc4652f9854)), closes [#1018](https://github.com/hawk90/revue/issues/1018)
* **widget:** terminal cursor keeps its background, scroll marker placed by columns ([#1424](https://github.com/hawk90/revue/issues/1424)) ([ff38b1d](https://github.com/hawk90/revue/commit/ff38b1d2fcbcfe4e8d4c9139974886b143c97d61)), closes [#1087](https://github.com/hawk90/revue/issues/1087)
* **widget:** terminal reads backspace, erase in line, cursor moves and the pending wrap as xterm does ([#1465](https://github.com/hawk90/revue/issues/1465)) ([cd528d2](https://github.com/hawk90/revue/commit/cd528d2b651aee3135f51addebfdad4f4a14be57)), closes [#1423](https://github.com/hawk90/revue/issues/1423) [#1462](https://github.com/hawk90/revue/issues/1462)
* **widget:** textarea colors its find matches, cursor and line numbers again ([#1442](https://github.com/hawk90/revue/issues/1442)) ([a355551](https://github.com/hawk90/revue/commit/a355551a5a24fcffbe3e7900ebb0f176c8ae32f5)), closes [#1007](https://github.com/hawk90/revue/issues/1007)
* **widget:** textarea scrolls by the rows it is given ([#1450](https://github.com/hawk90/revue/issues/1450)) ([28c8e5f](https://github.com/hawk90/revue/commit/28c8e5f0b008217284b9e41c02c2e6db34cf3902)), closes [#1420](https://github.com/hawk90/revue/issues/1420)
* **widget:** theme picker lists themes in a stable order and stays in its width ([#1436](https://github.com/hawk90/revue/issues/1436)) ([4eefc7a](https://github.com/hawk90/revue/commit/4eefc7a726f79509c8087f9b7fe717fa0798da16)), closes [#1097](https://github.com/hawk90/revue/issues/1097)
* **widget:** vim reaches the keys its types promise, and multiplies operator counts ([#1440](https://github.com/hawk90/revue/issues/1440)) ([3018286](https://github.com/hawk90/revue/commit/3018286bf1c7d4ee86a608575c0eedc6d71d0284)), closes [#1081](https://github.com/hawk90/revue/issues/1081) [#1363](https://github.com/hawk90/revue/issues/1363)

## [3.14.0](https://github.com/hawk90/revue/compare/v3.13.0...v3.14.0) (2026-11-02)


### Features

* **app:** run on a terminal and events the caller owns, with ticks under any input ([#1392](https://github.com/hawk90/revue/issues/1392)) ([2dfd437](https://github.com/hawk90/revue/commit/2dfd43728edbdeefcd1d957041ad46dcf0f044b5))
* **utils:** a replaceable clock for animations, timers and ticks ([#1382](https://github.com/hawk90/revue/issues/1382)) ([ad6da04](https://github.com/hawk90/revue/commit/ad6da04bbcd84ddffefe2f457bbb999162f5a32d))


### Bug Fixes

* **app:** failed screen moves keep the stack, and router guards see the destination ([#1399](https://github.com/hawk90/revue/issues/1399)) ([6abfa54](https://github.com/hawk90/revue/commit/6abfa547d96a74fabf033ea718c35a9515a5c30e)), closes [#851](https://github.com/hawk90/revue/issues/851) [#852](https://github.com/hawk90/revue/issues/852) [#1369](https://github.com/hawk90/revue/issues/1369)
* **app:** history moves ask the guards, and replace works on the root screen ([#1405](https://github.com/hawk90/revue/issues/1405)) ([2c417fc](https://github.com/hawk90/revue/commit/2c417fc55f237a8869ae6bbec33d474f09d8da05)), closes [#1397](https://github.com/hawk90/revue/issues/1397) [#1398](https://github.com/hawk90/revue/issues/1398)
* **app:** hot reload is unwind safe on every OS ([#1415](https://github.com/hawk90/revue/issues/1415)) ([a4ea0e8](https://github.com/hawk90/revue/commit/a4ea0e8449a41ce959d247bbe6e4d3694f36a111)), closes [#1414](https://github.com/hawk90/revue/issues/1414)
* **css:** animation and transition values keep their structure ([#1404](https://github.com/hawk90/revue/issues/1404)) ([16d7931](https://github.com/hawk90/revue/commit/16d79313045541fcfc95bc8c5662b7a187f0d0e0)), closes [#866](https://github.com/hawk90/revue/issues/866) [#1206](https://github.com/hawk90/revue/issues/1206)
* **deps:** move to sysinfo 0.40 ([#1387](https://github.com/hawk90/revue/issues/1387)) ([cc7a0bf](https://github.com/hawk90/revue/commit/cc7a0bf90c36a53a69e988ce2a80f452d783c5df))
* **deps:** move unicode-width to Unicode 18 ([#1389](https://github.com/hawk90/revue/issues/1389)) ([9a9a6e4](https://github.com/hawk90/revue/commit/9a9a6e425f79340789839953a7ee194b46cfa260))
* **deps:** update non-major dependencies ([#1385](https://github.com/hawk90/revue/issues/1385)) ([312487a](https://github.com/hawk90/revue/commit/312487a162221cd49eb23581f7af1d303260ad00))
* **dom:** an open modal keeps Tab and clicks inside itself ([#1394](https://github.com/hawk90/revue/issues/1394)) ([0326e5b](https://github.com/hawk90/revue/commit/0326e5bed5fb77b09a30ce3d565cf82cbf58b713)), closes [#1193](https://github.com/hawk90/revue/issues/1193)
* **dom:** sibling selectors follow a reorder of the siblings before them ([#1411](https://github.com/hawk90/revue/issues/1411)) ([7c88786](https://github.com/hawk90/revue/commit/7c88786d15b2669adfd5fc21fd67f86ab221fc50)), closes [#1408](https://github.com/hawk90/revue/issues/1408)
* **event:** swipes fire with motion events, and swapped element ids stay findable ([#1400](https://github.com/hawk90/revue/issues/1400)) ([f321bfc](https://github.com/hawk90/revue/commit/f321bfcec1386a1cb6007d4d1e8250a427ebc98d)), closes [#870](https://github.com/hawk90/revue/issues/870) [#872](https://github.com/hawk90/revue/issues/872)
* **patterns:** lazy loaders report failure, LazySync waits, and KeyHandler is re-exported ([#1403](https://github.com/hawk90/revue/issues/1403)) ([e0fa54a](https://github.com/hawk90/revue/commit/e0fa54a86a9d6751e0181e9b803e34f24326d88d)), closes [#822](https://github.com/hawk90/revue/issues/822) [#823](https://github.com/hawk90/revue/issues/823) [#824](https://github.com/hawk90/revue/issues/824) [#828](https://github.com/hawk90/revue/issues/828)
* **plugin:** track each plugin's lifecycle, and tick only mounted ones ([#1396](https://github.com/hawk90/revue/issues/1396)) ([91f58d8](https://github.com/hawk90/revue/commit/91f58d8d8865726269cd007f15182116983f4bd0)), closes [#1192](https://github.com/hawk90/revue/issues/1192) [#877](https://github.com/hawk90/revue/issues/877)
* **runtime:** bound the selector cache, borrow json rows, and report closed worker channels ([#1401](https://github.com/hawk90/revue/issues/1401)) ([3d654a1](https://github.com/hawk90/revue/commit/3d654a156f572ef3fe5b578e61b648ae37cb2b9b)), closes [#1196](https://github.com/hawk90/revue/issues/1196) [#860](https://github.com/hawk90/revue/issues/860) [#1213](https://github.com/hawk90/revue/issues/1213)
* **testing:** a check that passes must have compared the right thing ([#1391](https://github.com/hawk90/revue/issues/1391)) ([f352c48](https://github.com/hawk90/revue/commit/f352c48f4a9dc7aa19f5d5888c317279a85d364a))
* **utils:** pausing keeps the time, for animations, timers and toasts ([#1390](https://github.com/hawk90/revue/issues/1390)) ([f5185b0](https://github.com/hawk90/revue/commit/f5185b03f1e921d6af1b831bd6eb5215cccd2987))
* **widget:** date pickers start on the local date and time ([#1412](https://github.com/hawk90/revue/issues/1412)) ([bcd8083](https://github.com/hawk90/revue/commit/bcd80838be33f606b8314147766feb6a35812453)), closes [#1210](https://github.com/hawk90/revue/issues/1210)

## [3.13.0](https://github.com/hawk90/revue/compare/v3.12.0...v3.13.0) (2026-11-01)


### Features

* **widget:** give FilePicker the keys its help line lists ([#1360](https://github.com/hawk90/revue/issues/1360)) ([a4fad21](https://github.com/hawk90/revue/commit/a4fad214eab7d9ebc8bb4ca28da34c284e227900))


### Bug Fixes

* **deps:** update non-major dependencies ([#1325](https://github.com/hawk90/revue/issues/1325)) ([a855b58](https://github.com/hawk90/revue/commit/a855b589720a8e2bd28ca8a8fc004b9cf09d2db3))
* **utils:** copy every cursor's selection, and clear vim's waiting g ([#1367](https://github.com/hawk90/revue/issues/1367)) ([7e628af](https://github.com/hawk90/revue/commit/7e628afe7adaf55a376a6ee1fbb0430870ca688e))
* **utils:** make multi-cursor edits near linear, and bound undo by bytes ([#1365](https://github.com/hawk90/revue/issues/1365)) ([07d69a2](https://github.com/hawk90/revue/commit/07d69a2b7375cf42e2601f41ba03cee4ede91a2c))
* **widget:** build tree-sitter grammars on first use, and skip pathological nesting ([#1362](https://github.com/hawk90/revue/issues/1362)) ([5958d03](https://github.com/hawk90/revue/commit/5958d0387f30bd80d816337c3bdde0487424871d))
* **widget:** carry vim's count with its action, and cancel a stray operator ([#1364](https://github.com/hawk90/revue/issues/1364)) ([6df7240](https://github.com/hawk90/revue/commit/6df72401ef69b906913d6e206906e6d60ddf22ec))
* **widget:** draw DropZone into its area with min_height as a lower bound, and finish StatusIndicator's sizes ([#1339](https://github.com/hawk90/revue/issues/1339)) ([716542c](https://github.com/hawk90/revue/commit/716542cea7be899c8fd0d26243529a1b0fde8145))
* **widget:** finish Avatar's fallback, background, initials and icon ([#1335](https://github.com/hawk90/revue/issues/1335)) ([8639eae](https://github.com/hawk90/revue/commit/8639eae9bee991e4f5f457bf0b0e5b444cd31783))
* **widget:** give a filling child's CSS minimum a slot in a content-sized stack ([#1350](https://github.com/hawk90/revue/issues/1350)) ([b7b78fc](https://github.com/hawk90/revue/commit/b7b78fce616c2e5a7aed4fa56957aee4761cfda0))
* **widget:** hold a widget's own minimum in a content-sized stack ([#1352](https://github.com/hawk90/revue/issues/1352)) ([fe92544](https://github.com/hawk90/revue/commit/fe92544fece31cd54a899e8aba06f7afcfec7625))
* **widget:** keep a cell for each measured child in a shrinking stack, and none for one that measured nothing ([#1345](https://github.com/hawk90/revue/issues/1345)) ([4517763](https://github.com/hawk90/revue/commit/4517763b964c1c583c55c0c603ddb8e4309ee5e9))
* **widget:** keep caller-sized geometry from overflowing ([#1354](https://github.com/hawk90/revue/issues/1354)) ([0b9638d](https://github.com/hawk90/revue/commit/0b9638dcef5499af8d1138cafc23263af209c7a4))
* **widget:** let ColorPicker's palette use the preview's rows when the preview is off ([#1346](https://github.com/hawk90/revue/issues/1346)) ([0cd3411](https://github.com/hawk90/revue/commit/0cd3411649e93b08c78ba3ae7300d7b72ddc14e1))
* **widget:** let n and N be typed into a Tree search ([#1358](https://github.com/hawk90/revue/issues/1358)) ([75cb76c](https://github.com/hawk90/revue/commit/75cb76cd65d68d0487fbb4a4ae34764bdb984f1d))
* **widget:** make the editors and other widgets that show focus focusable ([#1357](https://github.com/hawk90/revue/issues/1357)) ([9c19549](https://github.com/hawk90/revue/commit/9c19549000aa7c8e796c836398df47493ff31e9c))
* **widget:** mark MultiSelect tags scrolled off to the left ([#1359](https://github.com/hawk90/revue/issues/1359)) ([c495e3c](https://github.com/hawk90/revue/commit/c495e3c9308f15161e1ba911d4a1819096aa1e45))
* **widget:** measure and align Text line by line, and give zero-width chars no cell ([#1334](https://github.com/hawk90/revue/issues/1334)) ([a395e91](https://github.com/hawk90/revue/commit/a395e91c0aeafd06a4178fb85aa204c8f521014b))
* **widget:** measure the content-sized widgets that answered None ([#1332](https://github.com/hawk90/revue/issues/1332)) ([d9c17d6](https://github.com/hawk90/revue/commit/d9c17d664581b7834357b78bfc4585e093497560))
* **widget:** one selection style and the clipboard keys in every field ([#1366](https://github.com/hawk90/revue/issues/1366)) ([c1bb290](https://github.com/hawk90/revue/commit/c1bb290bcda5d938d33799ac6d04e174decb9bdc))
* **widget:** paint a stylesheet background into Avatar's shape, not around it ([#1351](https://github.com/hawk90/revue/issues/1351)) ([40ad50a](https://github.com/hawk90/revue/commit/40ad50adc963d8d6e112631be4118d12e61c2b9b))
* **widget:** pass a filling child's minimum through Border, Card and the other wrappers ([#1348](https://github.com/hawk90/revue/issues/1348)) ([7615124](https://github.com/hawk90/revue/commit/7615124f577e044773a8c73b4187f627b57e1f3d))
* **widget:** put back RichTextEditor's cursor and selection on undo ([#1361](https://github.com/hawk90/revue/issues/1361)) ([1d5aff0](https://github.com/hawk90/revue/commit/1d5aff05c7c4be901cf71041767b744ced6cde5c))

## [3.12.0](https://github.com/hawk90/revue/compare/v3.11.1...v3.12.0) (2026-10-24)


### Features

* **utils:** add EditState, one edit model for single-line and multi-line text fields ([#1283](https://github.com/hawk90/revue/issues/1283)) ([7cc0edf](https://github.com/hawk90/revue/commit/7cc0edfc1a2613c8d5c55ff948a11b4aa218b657))
* **widget:** edit CodeEditor with the shared EditState ([#1305](https://github.com/hawk90/revue/issues/1305)) ([4829984](https://github.com/hawk90/revue/commit/48299849b82f064b7b5d1a4583ec9162ba0c1bf2))
* **widget:** edit Input with the shared EditState ([#1284](https://github.com/hawk90/revue/issues/1284)) ([9df3a90](https://github.com/hawk90/revue/commit/9df3a9068645563330f9e597d28dcfb607d712b9))
* **widget:** edit TextArea with the shared EditState ([#1303](https://github.com/hawk90/revue/issues/1303)) ([baddd5f](https://github.com/hawk90/revue/commit/baddd5fe35bd5e5aff8460791fc822f0e9848e42))


### Bug Fixes

* **ansi:** read escape sequences with one scanner, so none leaks into text, and keep default colors apart from white and black ([#1279](https://github.com/hawk90/revue/issues/1279)) ([7ee240f](https://github.com/hawk90/revue/commit/7ee240f487c3dff83c6888bc3afbf9f6a27eb69e))
* **app:** stop HotReload's watcher off the dropping thread, and run the watch fault cases one at a time ([#1324](https://github.com/hawk90/revue/issues/1324)) ([a83423d](https://github.com/hawk90/revue/commit/a83423dad1af40d60247a488ea9848d539b5d05e))
* **devtools:** draw the inspector's rows by display width, found by checking the terminal output with an emulator ([#1286](https://github.com/hawk90/revue/issues/1286)) ([8627183](https://github.com/hawk90/revue/commit/86271836737dcc0990b485c7bc4793670f151aef))
* read SGR underline colors and drop stray controls in ANSI text, and keep RichText markup linear ([#1293](https://github.com/hawk90/revue/issues/1293)) ([8d64c5f](https://github.com/hawk90/revue/commit/8d64c5f4d1e543b474c3025094edd8b2774be0a8))
* **style:** resolve each CSS variable once per substitution, and stop a cycle at once ([#1321](https://github.com/hawk90/revue/issues/1321)) ([946316a](https://github.com/hawk90/revue/commit/946316a31ac14b55a11b63949ca49b4cea40825c))
* **testing:** read wide glyphs as one character and report found text by column, through one screen-text helper ([#1282](https://github.com/hawk90/revue/issues/1282)) ([813afca](https://github.com/hawk90/revue/commit/813afcabf215cf7a118f530a5fc16db1923fba1a))
* **testing:** write a wide glyph once in a visual golden file's text layer ([#1287](https://github.com/hawk90/revue/issues/1287)) ([22f3bf4](https://github.com/hawk90/revue/commit/22f3bf4f63c5bea1511413b1589c9d278a601f99))
* **text:** check widths and graphemes against the Unicode 17.0 data files, and give the three outliers terminal widths ([#1270](https://github.com/hawk90/revue/issues/1270)) ([7892be2](https://github.com/hawk90/revue/commit/7892be2d427a152fb99485f36fbf6ae52d3d15db))
* **text:** keep text after an indent that fills the width, and indent first only once in char wrap ([#1271](https://github.com/hawk90/revue/issues/1271)) ([2020cb7](https://github.com/hawk90/revue/commit/2020cb7571402e5cfb785f17fbb86a54b66fafd1))
* **utils:** count validator lengths in characters, and never say '0 months ago' ([#1267](https://github.com/hawk90/revue/issues/1267)) ([be0570f](https://github.com/hawk90/revue/commit/be0570f168e388cf7ec31efe81de81e178769594))
* **utils:** keep EditState Send and Sync, and make its line commands take whole line blocks ([#1292](https://github.com/hawk90/revue/issues/1292)) ([c06f14c](https://github.com/hawk90/revue/commit/c06f14ce15426e7326390d7107d2c48d9884277a))
* what the 3.12 anti-pattern sweep found in the text code ([#1295](https://github.com/hawk90/revue/issues/1295)) ([1a22c3b](https://github.com/hawk90/revue/commit/1a22c3b50f2d70e4bc818a00a61e21d3dd7178a0))
* **widget:** always draw TextArea's cursor in a wrapped line ([#1290](https://github.com/hawk90/revue/issues/1290)) ([041d3aa](https://github.com/hawk90/revue/commit/041d3aa2ae5ad4c1d03b59bb9f4782159b4c7f93))
* **widget:** close RichText markup tags by name, show brackets that are not a tag, and read background and hex colors ([#1278](https://github.com/hawk90/revue/issues/1278)) ([6fb7319](https://github.com/hawk90/revue/commit/6fb73195955792fb326426090146ac93099d46d1))
* **widget:** draw Combobox's cursor on its text only while it is focused ([#1306](https://github.com/hawk90/revue/issues/1306)) ([5583e96](https://github.com/hawk90/revue/commit/5583e960a2c733fa1e4a9bf01ba429fc9999993b))
* **widget:** edit CodeEditor's find and go-to-line boxes and Terminal's command line with EditState ([#1315](https://github.com/hawk90/revue/issues/1315)) ([21b173a](https://github.com/hawk90/revue/commit/21b173aeb7453cf0b3f03110ebc379b115ffad62))
* **widget:** edit every single-line field with EditState, drawn by one shared field ([#1294](https://github.com/hawk90/revue/issues/1294)) ([c107e05](https://github.com/hawk90/revue/commit/c107e053438fc34e3d406d5ef41fa81f8828d056))
* **widget:** edit SearchBar with EditState, and keep its error mark and placeholder clear of the cursor ([#1291](https://github.com/hawk90/revue/issues/1291)) ([20dbf6a](https://github.com/hawk90/revue/commit/20dbf6a18db1b03de6f1397af170fb13b2567e11))
* **widget:** edit the Select and MultiSelect search queries with EditState ([#1309](https://github.com/hawk90/revue/issues/1309)) ([a46a5ae](https://github.com/hawk90/revue/commit/a46a5ae5c2c2c67f7ad72fc16c5dc899fa887d82))
* **widget:** keep MaskedInput's cursor on a wide glyph cut by the field's right edge ([#1304](https://github.com/hawk90/revue/issues/1304)) ([2679c08](https://github.com/hawk90/revue/commit/2679c085bd1af32bb1909727b8b765f2fe00f9a1))
* **widget:** keep the outer color after a nested tree-sitter capture, and give highlight spans in characters within CRLF lines ([#1280](https://github.com/hawk90/revue/issues/1280)) ([b59605b](https://github.com/hawk90/revue/commit/b59605b82691cea249784b672752f276a9cbfff7))
* **widget:** let j and k be typed into a searchable MultiSelect and the command palette ([#1288](https://github.com/hawk90/revue/issues/1288)) ([03f2bbe](https://github.com/hawk90/revue/commit/03f2bbe2ff809b07e3d3b1c572a375d696266ae5))
* **widget:** mask MaskedInput per character as seen, the unit its cursor moves by ([#1314](https://github.com/hawk90/revue/issues/1314)) ([a9acff5](https://github.com/hawk90/revue/commit/a9acff5b9a1bd8a0c24db59cc6674f5d2672aeba))
* **widget:** wrap a Toast's message over its rows, and keep Toast and ToastQueue content inside narrow boxes ([#1274](https://github.com/hawk90/revue/issues/1274)) ([9879c15](https://github.com/hawk90/revue/commit/9879c15b6002a3458a3d038e347bb06e04d36fc0))
* **widget:** wrap Tooltip and Popover text with the shared word wrap, to the area's width ([#1272](https://github.com/hawk90/revue/issues/1272)) ([4120b82](https://github.com/hawk90/revue/commit/4120b82a8dbc83ac8e0c2903f8bd7b2a84271af8))

### Deprecations

* **widget:** `textarea::Cursor`, `textarea::CursorSet` and `code_editor::EditOp` are deprecated; TextArea and CodeEditor now edit with `utils::EditState`. They are removed in 4.0 ([#1313](https://github.com/hawk90/revue/issues/1313))

## [3.11.1](https://github.com/hawk90/revue/compare/v3.11.0...v3.11.1) (2026-10-22)


### Bug Fixes

* **render:** give every wide glyph its continuation cell, and lay out caller text in terminal columns ([#1264](https://github.com/hawk90/revue/issues/1264)) ([21f79a3](https://github.com/hawk90/revue/commit/21f79a339caf310c7105368e9af7bbdcb5bfa713))
* **text:** measure and draw with one width table, from Unicode's East Asian Width ([#1262](https://github.com/hawk90/revue/issues/1262)) ([f6ae389](https://github.com/hawk90/revue/commit/f6ae3897ac99816ef3157bd349dd5fea2cf6f2f0))

## [3.11.0](https://github.com/hawk90/revue/compare/v3.10.2...v3.11.0) (2026-10-22)


### Features

* **utils:** add ScrollState and KeyedSelection, the shared scroll and selection models ([#1228](https://github.com/hawk90/revue/issues/1228)) ([a13cb8d](https://github.com/hawk90/revue/commit/a13cb8d0439906fdf889ff404e0e95dee3878740))


### Bug Fixes

* **aistream, httpclient, terminal:** scroll content views with ScrollState ([#1237](https://github.com/hawk90/revue/issues/1237)) ([f4eda62](https://github.com/hawk90/revue/commit/f4eda62252a85425e4b3e0aa9fdad2d8f0c5c409))
* **builders:** give the same widget in any builder order ([#1243](https://github.com/hawk90/revue/issues/1243)) ([ebc083e](https://github.com/hawk90/revue/commit/ebc083e2a44048b1e79d322ed4d82249f20364a2))
* **calendar:** show the month that holds the selection whenever it changes ([#1239](https://github.com/hawk90/revue/issues/1239)) ([b9ac292](https://github.com/hawk90/revue/commit/b9ac292c0bd6fee335c39fb3305e3c4c019e7bd9))
* **cascade:** merge every inline style field, not 19 of the 39 ([#1227](https://github.com/hawk90/revue/issues/1227)) ([5713cf6](https://github.com/hawk90/revue/commit/5713cf631d0ef06b26be105e7d230d19ffbe81f3))
* **csv_viewer:** keep the sort indicator, leave out ragged cells, and scroll without jumping ([#1241](https://github.com/hawk90/revue/issues/1241)) ([bba458c](https://github.com/hawk90/revue/commit/bba458c4911c95e23b3e13c475b7549f55deaea6))
* **datagrid, timeline, modal, code_editor:** keep selections on their items when the items change ([#1244](https://github.com/hawk90/revue/issues/1244)) ([209eac4](https://github.com/hawk90/revue/commit/209eac42fddffdcf4e41899b7191b425ff88abc8))
* **dropdowns, sidebar, notification:** keep the highlight on drawn rows and on its item ([#1231](https://github.com/hawk90/revue/issues/1231)) ([2efefd8](https://github.com/hawk90/revue/commit/2efefd891176ae043173c6b796e150399cf6904f))
* **filepicker:** scroll in the area's rows, keep chosen paths and the highlight through a refresh ([#1236](https://github.com/hawk90/revue/issues/1236)) ([1fff5e7](https://github.com/hawk90/revue/commit/1fff5e71257e924ea2d690f3d6babdcc76a724a7))
* **filetree:** keep the selection on its entry, collapse on Left, and scroll without jumping ([#1240](https://github.com/hawk90/revue/issues/1240)) ([2ded8e3](https://github.com/hawk90/revue/commit/2ded8e34fdff1e0fd4e45d9813db7e6bb011ed13))
* **json_viewer, timeline, option_list, sortable:** scroll with ScrollState and keep the selection on its item ([#1249](https://github.com/hawk90/revue/issues/1249)) ([fa9c5b3](https://github.com/hawk90/revue/commit/fa9c5b38567487978831f6829a0051f7a2fecb90))
* **log_viewer:** scroll with ScrollState and keep the selection by entry ([#1229](https://github.com/hawk90/revue/issues/1229)) ([cc27807](https://github.com/hawk90/revue/commit/cc278074af4b1991b5c6a9802bbcaf9ae78987e4))
* **macros:** reject generic types and unions in derive(Store) with a clear error, and pin it ([#1247](https://github.com/hawk90/revue/issues/1247)) ([372dabf](https://github.com/hawk90/revue/commit/372dabf8f31118e330f8988a6d71027283f07d7b))
* **menu, theme_picker:** scroll the selected item into view ([#1235](https://github.com/hawk90/revue/issues/1235)) ([c9a86d7](https://github.com/hawk90/revue/commit/c9a86d72810a06609af67bdfa4123444e7afa834))
* **procmon:** keep the selection on its process and scroll it into view ([#1238](https://github.com/hawk90/revue/issues/1238)) ([1e9c98c](https://github.com/hawk90/revue/commit/1e9c98c89faa8cf70461105e81e217c28260b01c))
* **reactive:** deliver a signal set on another thread to the dependents tracked here ([#1246](https://github.com/hawk90/revue/issues/1246)) ([5d82a6e](https://github.com/hawk90/revue/commit/5d82a6ebb8084837fb7e5282a4ef6c351d960e27))
* **reactive:** skip a subscriber dropped earlier in the same notify round ([#1226](https://github.com/hawk90/revue/issues/1226)) ([2eadab9](https://github.com/hawk90/revue/commit/2eadab9a32a45cec30ace543717a2a0636bce4b6))
* **rich_text_editor, diff, markdown_presentation:** scroll with ScrollState ([#1248](https://github.com/hawk90/revue/issues/1248)) ([39ba182](https://github.com/hawk90/revue/commit/39ba182f7e431d1f2be85b225f0c2260472fa217))
* **rich_text_editor:** record shortcuts, selection deletes, merges and emptying the last block as one undo step ([#1245](https://github.com/hawk90/revue/issues/1245)) ([020e46f](https://github.com/hawk90/revue/commit/020e46fad2ebfd309d15c2246d4784653298937d))
* **richlog:** scroll in rows with ScrollState and keep the selection by entry ([#1230](https://github.com/hawk90/revue/issues/1230)) ([3f3a3db](https://github.com/hawk90/revue/commit/3f3a3db1327b38b45dc04b948a49beb7c9ac43bd))
* **richtext:** drop control characters instead of writing them into the buffer ([#1222](https://github.com/hawk90/revue/issues/1222)) ([cd1c9c4](https://github.com/hawk90/revue/commit/cd1c9c443fcb26bc36f50b8fd24aebce914d5500))
* **selection_list:** scroll the highlight into view in the area's rows, and keep disabled items unselected ([#1234](https://github.com/hawk90/revue/issues/1234)) ([d525239](https://github.com/hawk90/revue/commit/d5252395c31f6300a9769dc6bea4aa59e5518a4e))
* **store:** derive(Store) ids from the type's full path, not the first 8 bytes of its name ([#1224](https://github.com/hawk90/revue/issues/1224)) ([d9b6247](https://github.com/hawk90/revue/commit/d9b62470522853e3d65a420367f684243d358359))
* **tabs, accordion:** scroll the selected tab and section into view ([#1232](https://github.com/hawk90/revue/issues/1232)) ([1dd87a2](https://github.com/hawk90/revue/commit/1dd87a246b027852a24e437168b6f6f532db2817))
* **textarea, input, selection:** fix the undo, selection and paging bugs that new model-based state tests found ([#1250](https://github.com/hawk90/revue/issues/1250)) ([70c07c5](https://github.com/hawk90/revue/commit/70c07c5c66118acbe5882100e109596ab61549c1))
* **tree:** keep the multi-selection on its nodes, search only selectable nodes, and scroll to the selection ([#1233](https://github.com/hawk90/revue/issues/1233)) ([1d2aa90](https://github.com/hawk90/revue/commit/1d2aa903167f1364a8cf555b112fa10b64a98465))
* **virtuallist:** scroll in rows: draw variable heights, the row offset, Center mode and aligned jumps ([#1242](https://github.com/hawk90/revue/issues/1242)) ([03011ff](https://github.com/hawk90/revue/commit/03011ff335c5be2a5d56e02863bfddb04cf4a7fb))

## [3.10.2](https://github.com/hawk90/revue/compare/v3.10.1...v3.10.2) (2026-10-19)


### Bug Fixes

* **chart:** place axis ticks without dividing by zero or overflowing u16 ([#1124](https://github.com/hawk90/revue/issues/1124)) ([eea9a80](https://github.com/hawk90/revue/commit/eea9a80767551ed23fd792be3148abb627e325cd))
* **deps:** update non-major dependencies ([#1115](https://github.com/hawk90/revue/issues/1115)) ([823f88f](https://github.com/hawk90/revue/commit/823f88fa8058375095cc2cda8689ab1a400831cf))
* **filepicker:** keep a save name inside the current directory ([#1135](https://github.com/hawk90/revue/issues/1135)) ([5269448](https://github.com/hawk90/revue/commit/526944897004077f7b8dba573686d5ba64ea4bb0))
* **grid:** span one track for an explicit start without an end instead of panicking ([#1127](https://github.com/hawk90/revue/issues/1127)) ([1b35a45](https://github.com/hawk90/revue/commit/1b35a455975faab9b79d43e06c9cd9d698f54fd7))
* **heatmap:** build from_flat rows from the data that exists instead of panicking ([#1126](https://github.com/hawk90/revue/issues/1126)) ([e25a128](https://github.com/hawk90/revue/commit/e25a1289d902cbe331ea8fe29f01d16d1a671663))
* **masked_input:** keep the secret out of Debug and end the peek when the cursor moves ([#1136](https://github.com/hawk90/revue/issues/1136)) ([5e3b1b3](https://github.com/hawk90/revue/commit/5e3b1b33b8a3b01e2534119f2f197a24a9d47a5a))
* **menu_bar:** draw no rows in a dropdown cut to one or two columns ([#1118](https://github.com/hawk90/revue/issues/1118)) ([f789626](https://github.com/hawk90/revue/commit/f7896266677c8f0b0c1488f51f533ec13cd56dd6))
* **multi_select:** keep the tag cursor on a tag after select_all so Right does not panic ([#1129](https://github.com/hawk90/revue/issues/1129)) ([a451c1b](https://github.com/hawk90/revue/commit/a451c1bbfdf454456d047752dd6e02413e10e052))
* **pagination:** saturate the page window's end so pages near u16::MAX do not panic ([#1122](https://github.com/hawk90/revue/issues/1122)) ([270874e](https://github.com/hawk90/revue/commit/270874eacc71be24762d5a6e9c3af69b4b5ecab4))
* **procmon:** saturate page_down so a huge page stops at the last process ([#1123](https://github.com/hawk90/revue/issues/1123)) ([bb8f9de](https://github.com/hawk90/revue/commit/bb8f9de67ff6888a17d461bdbb06ae2d0ce75ee6))
* **rich_text_editor:** drop the selection on every edit and keep its ends inside the text ([#1133](https://github.com/hawk90/revue/issues/1133)) ([bc93434](https://github.com/hawk90/revue/commit/bc93434b646e1e6051a8a308bd50e96f9f983028))
* **rich_text_editor:** record a merge and a deleted block, drop the history after unrecorded edits, and bounds-check undo ([#1132](https://github.com/hawk90/revue/issues/1132)) ([2c7e395](https://github.com/hawk90/revue/commit/2c7e395d23647b9ac7681ea1653a4f7d498fcff9))
* **richlog:** keep select_next from panicking when the filter hides every entry ([#1128](https://github.com/hawk90/revue/issues/1128)) ([3f3e0f8](https://github.com/hawk90/revue/commit/3f3e0f8b153d475dbe1d7a0a980d98f4541d4264))
* **sidebar:** draw nothing for a zero-width bar and stop the one-column bar from panicking ([#1117](https://github.com/hawk90/revue/issues/1117)) ([fd5c8e4](https://github.com/hawk90/revue/commit/fd5c8e4ae5cde5494753e7fb85daf5591d948226))
* **skeleton:** draw nothing for a circle in a zero-height area ([#1120](https://github.com/hawk90/revue/issues/1120)) ([b20d2c5](https://github.com/hawk90/revue/commit/b20d2c514e17445e93f342512d64fdef067c974f))
* sort floats with total_cmp so a NaN in the data does not panic the sort ([#1125](https://github.com/hawk90/revue/issues/1125)) ([938397e](https://github.com/hawk90/revue/commit/938397e9779c2020360573b611386fa7faebf3e5))
* **toast:** draw nothing for width(0) instead of panicking ([#1119](https://github.com/hawk90/revue/issues/1119)) ([03f7efc](https://github.com/hawk90/revue/commit/03f7efc15e5274a98d88b21244d333f5e9ebe709))
* **tooltip:** saturate the anchor offsets so an anchor near u16::MAX does not panic ([#1121](https://github.com/hawk90/revue/issues/1121)) ([0636c12](https://github.com/hawk90/revue/commit/0636c1256360d2b715c0c8fa956e390ee0172387))
* **unicode:** map offsets from a lowercased copy back to the original string ([#1134](https://github.com/hawk90/revue/issues/1134)) ([0958039](https://github.com/hawk90/revue/commit/0958039814017f24e7c42fe9d0b7c3782f2a712e))
* **vim:** saturate the typed count so a long count does not panic ([#1130](https://github.com/hawk90/revue/issues/1130)) ([ca7c386](https://github.com/hawk90/revue/commit/ca7c386093b31d607ff44b4db4ebc4f1e3722a0b))

## [3.10.1](https://github.com/hawk90/revue/compare/v3.10.0...v3.10.1) (2026-10-15)


### Bug Fixes

* **csv_viewer:** keep the selection and the search in the shown order; has_header re-reads the rows ([#970](https://github.com/hawk90/revue/issues/970)) ([17ed329](https://github.com/hawk90/revue/commit/17ed329fd2082495e4b347e476580fc0f4bd6c5c))
* **deps:** update non-major dependencies ([#965](https://github.com/hawk90/revue/issues/965)) ([4c57803](https://github.com/hawk90/revue/commit/4c57803d5a4964bf0503602e42073fef7f4e86aa))
* **deps:** update rustls to 0.23.46 for RUSTSEC-2026-0346 to 0349 ([#1101](https://github.com/hawk90/revue/issues/1101)) ([ac148c7](https://github.com/hawk90/revue/commit/ac148c72dcdf2b6cac573e9fc3dec551421ce464))
* **filetree:** keep each child under its directory; fit sizes and wide names in the row ([#968](https://github.com/hawk90/revue/issues/968)) ([bc5db4c](https://github.com/hawk90/revue/commit/bc5db4ca78dab2b313c37c6da91e9d12ed6d27dd))
* **virtuallist:** draw with the custom renderer and survive items taller than the view ([#972](https://github.com/hawk90/revue/issues/972)) ([ecc253b](https://github.com/hawk90/revue/commit/ecc253baf6f2b7935fff25bd26961d60215c8175))

## [3.10.0](https://github.com/hawk90/revue/compare/v3.9.1...v3.10.0) (2026-10-11)


### Features

* **app:** let the handler keep Ctrl+C and Tab with prevent_default ([#959](https://github.com/hawk90/revue/issues/959)) ([2736b03](https://github.com/hawk90/revue/commit/2736b03079a84f200e80b7adde8ab983ba7ae909)), closes [#949](https://github.com/hawk90/revue/issues/949) [#958](https://github.com/hawk90/revue/issues/958)


### Bug Fixes

* **hooks:** run the pre-push tests for test-tree moves and deletions ([#935](https://github.com/hawk90/revue/issues/935)) ([d229a68](https://github.com/hawk90/revue/commit/d229a68c2cec50155ece346f14b18422006c2ef0)), closes [#936](https://github.com/hawk90/revue/issues/936)
* **table:** scroll every table to its selection; header and borders read the stylesheet ([#925](https://github.com/hawk90/revue/issues/925)) ([5fec65a](https://github.com/hawk90/revue/commit/5fec65a693ab602e92eeaf0da81039561e6f3991))
* **widget:** stop u16 underflow in narrow areas and tiny configured widths ([#922](https://github.com/hawk90/revue/issues/922)) ([49e50a6](https://github.com/hawk90/revue/commit/49e50a6262baac85e52c8b8b1ea1f929815aeae8))

## [3.9.1](https://github.com/hawk90/revue/compare/v3.9.0...v3.9.1) (2026-10-09)


### Bug Fixes

* **css,color_picker:** take hex colors of ASCII hex digits only ([#919](https://github.com/hawk90/revue/issues/919)) ([1815a5d](https://github.com/hawk90/revue/commit/1815a5dff6ce4508705c957f100dce44b4c82517))
* **css:** style every selector of a selector list, not only the first ([#917](https://github.com/hawk90/revue/issues/917)) ([448d28e](https://github.com/hawk90/revue/commit/448d28ebe41c143dfd1ed6799877b2ea76df7683))
* **render:** blank the other half of a wide glyph a write cuts in two ([#920](https://github.com/hawk90/revue/issues/920)) ([48edf05](https://github.com/hawk90/revue/commit/48edf057dbffd64a2f1c79883e4258c1294c394a))
* **render:** compare what hyperlinks and escape sequences say, not their ids ([#918](https://github.com/hawk90/revue/issues/918)) ([4cae191](https://github.com/hawk90/revue/commit/4cae1913adb70985551dc002d3d758dd93726518))
* **render:** keep paint order and wide cells in RenderBatch::optimize ([#921](https://github.com/hawk90/revue/issues/921)) ([f2cc8dc](https://github.com/hawk90/revue/commit/f2cc8dc391a8bc219942fa08c60b2e459723a78f))
* **textarea,input:** replace all without overlap, unbound Ctrl/Alt letters not typed, Ctrl+Backspace with a selection ([#914](https://github.com/hawk90/revue/issues/914)) ([09b1d59](https://github.com/hawk90/revue/commit/09b1d596d7aa250b03c7c93d382d907a05d61c08))
* **textarea:** make edits that span lines one undo step each ([#916](https://github.com/hawk90/revue/issues/916)) ([53753d2](https://github.com/hawk90/revue/commit/53753d2332f2ba1bbaa16fd20ce99f13948a75ca))

## [3.9.0](https://github.com/hawk90/revue/compare/v3.8.0...v3.9.0) (2026-10-09)


### Features

* **dock:** an IDE-style layout of areas built from SplitView and TabView, replacing DockManager ([#911](https://github.com/hawk90/revue/issues/911)) ([2c89049](https://github.com/hawk90/revue/commit/2c8904960f726c5b0af7e7247845441c9d7a9703))
* **layout:** shared state handles so docks nest in containers; rebuild the ide example on dock() ([#912](https://github.com/hawk90/revue/issues/912)) ([af64b48](https://github.com/hawk90/revue/commit/af64b48f39b394aa44d0a6be084da69d3a880e44))
* **split_view:** panes that hold widgets, sized from a SplitState the app keeps ([#907](https://github.com/hawk90/revue/issues/907)) ([9895a4a](https://github.com/hawk90/revue/commit/9895a4ac2b50bfe8b0042968ada5b0c4ecb3c988))
* **tab_view:** a tab bar and the selected tab's widget, switched through a TabState ([#909](https://github.com/hawk90/revue/issues/909)) ([4e4514c](https://github.com/hawk90/revue/commit/4e4514c33f38ce0a733c451fb25777cb40955b59))
* **tab_view:** choose when the tab bar shows, by default with two tabs or more ([#910](https://github.com/hawk90/revue/issues/910)) ([77b8a55](https://github.com/hawk90/revue/commit/77b8a55e0aaeef19d93542606bc038fa9130d930))


### Bug Fixes

* **textarea:** keep the final newline through set_content and get_content ([#913](https://github.com/hawk90/revue/issues/913)) ([69c04e3](https://github.com/hawk90/revue/commit/69c04e395941a9b106272a68df18af1daef4bbd0))

## [3.8.0](https://github.com/hawk90/revue/compare/v3.7.0...v3.8.0) (2026-10-09)


### Features

* **msrv:** raise the minimum supported Rust version to 1.95 ([#906](https://github.com/hawk90/revue/issues/906)) ([32231da](https://github.com/hawk90/revue/commit/32231da0b4e31ee0ba72cee0a1bf27ffb8b85318))


### Bug Fixes

* **event:** cut large pastes on a char boundary and drop key releases ([#905](https://github.com/hawk90/revue/issues/905)) ([7f718c8](https://github.com/hawk90/revue/commit/7f718c81103ca8eac884adddb1965571ba2059ff))
* **statusbar:** keep a one-column gap between sections when no separator is set ([#901](https://github.com/hawk90/revue/issues/901)) ([dbd5838](https://github.com/hawk90/revue/commit/dbd5838f4b1c4454ef9dd91f0e452960d69aa8ac))
* **text:** stop char wrapping from looping forever on a wide char that does not fit ([#904](https://github.com/hawk90/revue/issues/904)) ([fbc43af](https://github.com/hawk90/revue/commit/fbc43af7f7388193bfd89064d856e6a307e2de70))

## [3.7.0](https://github.com/hawk90/revue/compare/v3.6.3...v3.7.0) (2026-10-08)


### Features

* **app:** draw modal and popup screens over the screen below ([#847](https://github.com/hawk90/revue/issues/847)) ([48e1450](https://github.com/hawk90/revue/commit/48e14500d01dd79a4094a2f9136cb9f2e1718d44))
* **devtools:** make the inspector honor its display settings ([#844](https://github.com/hawk90/revue/issues/844)) ([789b5bb](https://github.com/hawk90/revue/commit/789b5bb7873c8c6c7b8826beb0830accc1c466ee))
* **text:** make CharWidthTable honor its CJK and Nerd Font widths ([#843](https://github.com/hawk90/revue/issues/843)) ([91fc13c](https://github.com/hawk90/revue/commit/91fc13c8d2a9cb12471f44f584b7e2a72059c971))
* **widget:** deprecate three settings that cannot do anything ([#837](https://github.com/hawk90/revue/issues/837)) ([723e57c](https://github.com/hawk90/revue/commit/723e57c8939cdfdaae144c49dfe5f72e1dc4f13c))
* **widget:** let a narrow StatusBar leave out its least important sections ([#841](https://github.com/hawk90/revue/issues/841)) ([637d5b1](https://github.com/hawk90/revue/commit/637d5b14d5f6d52969cc7049e8929d748b43ecbd))
* **widget:** list Combobox options under their group headers ([#842](https://github.com/hawk90/revue/issues/842)) ([6bbf5ff](https://github.com/hawk90/revue/commit/6bbf5ffc9681ede849ae472c9d00c6f4579feb63))
* **widget:** make ThemePicker::show_preview hide the color swatches ([#839](https://github.com/hawk90/revue/issues/839)) ([1c7ab9e](https://github.com/hawk90/revue/commit/1c7ab9ee5cfc4cab6d3be9ad970ec70ed9b22301))


### Bug Fixes

* **cli:** update rustls and rustls-webpki past five advisories ([#840](https://github.com/hawk90/revue/issues/840)) ([5e39013](https://github.com/hawk90/revue/commit/5e39013a4df60d7c9bf2a14d8d912f919b4e18e1))
* **utils:** open URLs on Windows without going through cmd ([#896](https://github.com/hawk90/revue/issues/896)) ([dbcbe3d](https://github.com/hawk90/revue/commit/dbcbe3d16a685f5517ca22728ac2273f7e8245de))

## [3.6.3](https://github.com/hawk90/revue/compare/v3.6.2...v3.6.3) (2026-10-08)


### Bug Fixes

* **patterns:** make MessageState::set_with_duration a one-time override ([#832](https://github.com/hawk90/revue/issues/832)) ([d563d9f](https://github.com/hawk90/revue/commit/d563d9f567c75981bb3a35f50820c97c462892bc))
* **patterns:** stop AsyncTask::is_running from taking the result ([#831](https://github.com/hawk90/revue/issues/831)) ([1d5b962](https://github.com/hawk90/revue/commit/1d5b96200e781af4d45b98fae8c644c16a912e46))
* **reactive:** warn when an Effect handle is dropped right away ([#833](https://github.com/hawk90/revue/issues/833)) ([7e65788](https://github.com/hawk90/revue/commit/7e657882777704f56dad349c372825f6e92f1b6f))

## [3.6.2](https://github.com/hawk90/revue/compare/v3.6.1...v3.6.2) (2026-10-08)


### Bug Fixes

* **reactive:** an incremental computed follows its source ([#819](https://github.com/hawk90/revue/issues/819)) ([c53922a](https://github.com/hawk90/revue/commit/c53922ae933e77566f75a0d729bb8bfacf670f63))

## [3.6.1](https://github.com/hawk90/revue/compare/v3.6.0...v3.6.1) (2026-10-08)


### Bug Fixes

* **reactive:** a computed value notifies what reads it when its inputs change ([#816](https://github.com/hawk90/revue/issues/816)) ([cedf9d0](https://github.com/hawk90/revue/commit/cedf9d0c8e13a2faaf525250a80393d75650e43e))
* **reactive:** batch defers effects and subscriptions until it ends ([b95c7aa](https://github.com/hawk90/revue/commit/b95c7aaf0334870c9b02cdaacaed60c37e76a100))
* **utils:** shorten_path keeps the separator between the components it keeps ([f29f974](https://github.com/hawk90/revue/commit/f29f9748b7852706f13812d46e2d16b52803e2be))

## [3.6.0](https://github.com/hawk90/revue/compare/v3.5.0...v3.6.0) (2026-10-08)


### Features

* **widget:** input, form and feedback widgets honor their stored settings ([#799](https://github.com/hawk90/revue/issues/799)) ([a01637a](https://github.com/hawk90/revue/commit/a01637a2ffcfe7ec8430588d88022260cd98d672))


### Bug Fixes

* **widget:** data widgets honor their stored settings ([#799](https://github.com/hawk90/revue/issues/799)) ([#808](https://github.com/hawk90/revue/issues/808)) ([ed865fe](https://github.com/hawk90/revue/commit/ed865feca78846410d486db6d6bb6df8a44ccc77))
* **widget:** display and developer widgets honor their stored settings ([#799](https://github.com/hawk90/revue/issues/799)) ([#807](https://github.com/hawk90/revue/issues/807)) ([1ef1a8b](https://github.com/hawk90/revue/commit/1ef1a8b267d6876ed5f2c6bd8f47c6757d68057d))
* **widget:** six layout widgets honor their min/max size builders ([#799](https://github.com/hawk90/revue/issues/799)) ([#806](https://github.com/hawk90/revue/issues/806)) ([0ba9b57](https://github.com/hawk90/revue/commit/0ba9b5718273e80963c8276520307507cfc3bd39))

## [3.5.0](https://github.com/hawk90/revue/compare/v3.4.0...v3.5.0) (2026-10-08)


### Features

* **devtools:** read back a time-travel export with TimeTravelDebugger::import_json ([#794](https://github.com/hawk90/revue/issues/794)) ([361edf3](https://github.com/hawk90/revue/commit/361edf3318d42a731a6b21fab12858adcb94a891))
* **reactive:** add ContextScope::provider for a provider limited to a scope ([#792](https://github.com/hawk90/revue/issues/792)) ([5e29b6a](https://github.com/hawk90/revue/commit/5e29b6adfaa3f3b80cc645d44a4a712563ca1a55))
* **widget:** make Tree, ScreenStack and Screen Clone ([#796](https://github.com/hawk90/revue/issues/796)) ([6690832](https://github.com/hawk90/revue/commit/6690832bb2602c39417dc9ced1a5c1c67ae2aa43))


### Bug Fixes

* **event:** a disabled IME ignores composition updates; document the state machine ([#797](https://github.com/hawk90/revue/issues/797)) ([039f1f5](https://github.com/hawk90/revue/commit/039f1f5be0338f0956c26061e894c1db00534368))
* **keymap:** chord_timeout now expires an unfinished chord ([#795](https://github.com/hawk90/revue/issues/795)) ([f05ee74](https://github.com/hawk90/revue/commit/f05ee740d6eee50bace8c592321cd2abbd642444))

## [3.4.0](https://github.com/hawk90/revue/compare/v3.3.3...v3.4.0) (2026-10-08)


### Features

* **plugin:** disable a plugin whose hook panics instead of ending the app ([#786](https://github.com/hawk90/revue/issues/786)) ([2dda22b](https://github.com/hawk90/revue/commit/2dda22bddcadee3a8683be96978d3e71b6d64d4a))
* **query:** one case rule for every string comparison, and Case to pick it ([#791](https://github.com/hawk90/revue/issues/791)) ([0d5724d](https://github.com/hawk90/revue/commit/0d5724d7a2c98ed704c44bf52504b68d6d4ce2ff))
* **tasks:** dropping a TaskRunner or WorkerPool no longer waits for its tasks ([#787](https://github.com/hawk90/revue/issues/787)) ([172cc36](https://github.com/hawk90/revue/commit/172cc36b9cc11ef6fc2ed786b3e0f444c56398b5))
* **widget:** [[ writes a literal [ in RichText markup, and RichText::escape ([#789](https://github.com/hawk90/revue/issues/789)) ([1d2f8a7](https://github.com/hawk90/revue/commit/1d2f8a746a21d96b9ca089772ecada2254caa883))


### Bug Fixes

* **render:** overflow: hidden also clips widgets that write to the buffer ([#788](https://github.com/hawk90/revue/issues/788)) ([421bb43](https://github.com/hawk90/revue/commit/421bb43f59c541b7556f9334c55dfec4a734eeb7))

## [3.3.3](https://github.com/hawk90/revue/compare/v3.3.2...v3.3.3) (2026-10-07)


### Bug Fixes

* **render:** keep the terminal in TUI mode for panics revue catches ([#784](https://github.com/hawk90/revue/issues/784)) ([45aaaa3](https://github.com/hawk90/revue/commit/45aaaa3ace88f9bd17ae30cc46433648966bf81e))

## [3.3.2](https://github.com/hawk90/revue/compare/v3.3.1...v3.3.2) (2026-10-07)


### Bug Fixes

* **render:** give Kitty the pixel size of raw image data ([4d14323](https://github.com/hawk90/revue/commit/4d14323a355ddd93c816ca26f47fc298f85ac853))
* **render:** honor the overflow clip in RenderContext::get_mut ([4d14323](https://github.com/hawk90/revue/commit/4d14323a355ddd93c816ca26f47fc298f85ac853))
* **render:** honor the overflow: hidden clip in the text drawing primitives ([1738c52](https://github.com/hawk90/revue/commit/1738c52d94297a752315521656fea10f4dd2f26b))
* **slider:** accept a range given high to low ([4d14323](https://github.com/hawk90/revue/commit/4d14323a355ddd93c816ca26f47fc298f85ac853))
* **textarea:** restore the cursor by characters on undo ([4d14323](https://github.com/hawk90/revue/commit/4d14323a355ddd93c816ca26f47fc298f85ac853))

## [3.3.1](https://github.com/hawk90/revue/compare/v3.3.0...v3.3.1) (2026-10-07)


### Bug Fixes

* **clipboard:** bound the whole tool call, not just the tool process ([0197d9b](https://github.com/hawk90/revue/commit/0197d9bc5c5f58325d2cf427e5c77fb4396bcc1b))
* **clipboard:** kill a clipboard tool that does not finish ([0197d9b](https://github.com/hawk90/revue/commit/0197d9bc5c5f58325d2cf427e5c77fb4396bcc1b))
* **code-editor:** refresh the find matches when the content is replaced ([5ca5243](https://github.com/hawk90/revue/commit/5ca5243f94357460815e600cf6bd2a8b01513420))
* **csv-viewer:** reset the selection and search when the data changes ([5ca5243](https://github.com/hawk90/revue/commit/5ca5243f94357460815e600cf6bd2a8b01513420))
* **csv-viewer:** search only the columns the viewer shows ([5ca5243](https://github.com/hawk90/revue/commit/5ca5243f94357460815e600cf6bd2a8b01513420))
* **datagrid:** keep the selection on a row when the rows shrink ([5ca5243](https://github.com/hawk90/revue/commit/5ca5243f94357460815e600cf6bd2a8b01513420))
* **datetime-picker:** keep a real date when the month changes ([5ca5243](https://github.com/hawk90/revue/commit/5ca5243f94357460815e600cf6bd2a8b01513420))
* **datetime-picker:** stop date navigation at the allowed range ([5ca5243](https://github.com/hawk90/revue/commit/5ca5243f94357460815e600cf6bd2a8b01513420))
* **event:** call custom event handlers outside the handler-table lock ([0197d9b](https://github.com/hawk90/revue/commit/0197d9bc5c5f58325d2cf427e5c77fb4396bcc1b))
* **filepicker:** list a file whose name is not valid UTF-8 ([0197d9b](https://github.com/hawk90/revue/commit/0197d9bc5c5f58325d2cf427e5c77fb4396bcc1b))
* **filepicker:** report a directory it cannot list instead of entering it ([0197d9b](https://github.com/hawk90/revue/commit/0197d9bc5c5f58325d2cf427e5c77fb4396bcc1b))
* **hot-reload:** hold back a debounced change instead of dropping it ([0197d9b](https://github.com/hawk90/revue/commit/0197d9bc5c5f58325d2cf427e5c77fb4396bcc1b))
* **input:** drop an empty selection when Backspace or Delete edits ([5ca5243](https://github.com/hawk90/revue/commit/5ca5243f94357460815e600cf6bd2a8b01513420))
* **io:** cap file reads at the size limit, not just the metadata check ([0197d9b](https://github.com/hawk90/revue/commit/0197d9bc5c5f58325d2cf427e5c77fb4396bcc1b))
* **json-viewer:** keep the selection visible after collapse_all ([5ca5243](https://github.com/hawk90/revue/commit/5ca5243f94357460815e600cf6bd2a8b01513420))
* **log-viewer:** keep the current search match within the matches ([5ca5243](https://github.com/hawk90/revue/commit/5ca5243f94357460815e600cf6bd2a8b01513420))
* **menu:** skip a dropdown whose menu starts past the area ([5ca5243](https://github.com/hawk90/revue/commit/5ca5243f94357460815e600cf6bd2a8b01513420))
* **multi-select:** keep the tag cursor on a tag when tags go away ([5ca5243](https://github.com/hawk90/revue/commit/5ca5243f94357460815e600cf6bd2a8b01513420))
* **pagination:** stay on page 1 when there are no pages ([5ca5243](https://github.com/hawk90/revue/commit/5ca5243f94357460815e600cf6bd2a8b01513420))
* **plugin:** remember which plugins a failed init or mount already ran ([0197d9b](https://github.com/hawk90/revue/commit/0197d9bc5c5f58325d2cf427e5c77fb4396bcc1b))
* **popover:** saturate the anchor offsets ([5ca5243](https://github.com/hawk90/revue/commit/5ca5243f94357460815e600cf6bd2a8b01513420))
* **range-picker:** keep real dates when the month changes ([5ca5243](https://github.com/hawk90/revue/commit/5ca5243f94357460815e600cf6bd2a8b01513420))
* **reactive:** call SignalVec diff subscribers outside the subscriber lock ([0197d9b](https://github.com/hawk90/revue/commit/0197d9bc5c5f58325d2cf427e5c77fb4396bcc1b))
* **reactive:** count subscriber notifications toward the update-depth limit ([0197d9b](https://github.com/hawk90/revue/commit/0197d9bc5c5f58325d2cf427e5c77fb4396bcc1b))
* **reactive:** drop the result of a superseded use_async run ([0197d9b](https://github.com/hawk90/revue/commit/0197d9bc5c5f58325d2cf427e5c77fb4396bcc1b))
* **reactive:** end a batch whose closure panics ([0197d9b](https://github.com/hawk90/revue/commit/0197d9bc5c5f58325d2cf427e5c77fb4396bcc1b))
* **reactive:** flush a batch with the batch-depth borrow released ([0197d9b](https://github.com/hawk90/revue/commit/0197d9bc5c5f58325d2cf427e5c77fb4396bcc1b))
* **reactive:** panic on a computed cycle instead of deadlocking ([0197d9b](https://github.com/hawk90/revue/commit/0197d9bc5c5f58325d2cf427e5c77fb4396bcc1b))
* **reactive:** stop tracking when an effect or computed panics ([0197d9b](https://github.com/hawk90/revue/commit/0197d9bc5c5f58325d2cf427e5c77fb4396bcc1b))
* **rich-text-editor:** measure blocks in characters for the cursor ([5ca5243](https://github.com/hawk90/revue/commit/5ca5243f94357460815e600cf6bd2a8b01513420))
* **rich-text-editor:** skip the link dialog when it has no width ([5ca5243](https://github.com/hawk90/revue/commit/5ca5243f94357460815e600cf6bd2a8b01513420))
* **scroll-view:** clamp a stale offset to the viewport it is used in ([5ca5243](https://github.com/hawk90/revue/commit/5ca5243f94357460815e600cf6bd2a8b01513420))
* **slider:** ignore a NaN value ([5ca5243](https://github.com/hawk90/revue/commit/5ca5243f94357460815e600cf6bd2a8b01513420))
* **sortable:** cancel a drag when an item is removed under it ([5ca5243](https://github.com/hawk90/revue/commit/5ca5243f94357460815e600cf6bd2a8b01513420))
* **tabs:** ignore the '0' key instead of underflowing ([5ca5243](https://github.com/hawk90/revue/commit/5ca5243f94357460815e600cf6bd2a8b01513420))
* **tasks:** do not leave a task the full queue refused pending ([0197d9b](https://github.com/hawk90/revue/commit/0197d9bc5c5f58325d2cf427e5c77fb4396bcc1b))
* **tasks:** drop the result of a cancelled TaskRunner task ([0197d9b](https://github.com/hawk90/revue/commit/0197d9bc5c5f58325d2cf427e5c77fb4396bcc1b))
* **tasks:** keep the message of a task that panics or fails ([0197d9b](https://github.com/hawk90/revue/commit/0197d9bc5c5f58325d2cf427e5c77fb4396bcc1b))
* **textarea:** keep secondary cursors inside the text after an edit ([5ca5243](https://github.com/hawk90/revue/commit/5ca5243f94357460815e600cf6bd2a8b01513420))
* **worker:** fail a WorkerHandle whose future panics ([0197d9b](https://github.com/hawk90/revue/commit/0197d9bc5c5f58325d2cf427e5c77fb4396bcc1b))
* **worker:** keep a WorkerPool worker alive when its task panics ([0197d9b](https://github.com/hawk90/revue/commit/0197d9bc5c5f58325d2cf427e5c77fb4396bcc1b))
* **worker:** let cancel end a running future on tokio ([0197d9b](https://github.com/hawk90/revue/commit/0197d9bc5c5f58325d2cf427e5c77fb4396bcc1b))
* **worker:** make a WorkerChannel cancel always arrive and stay ([0197d9b](https://github.com/hawk90/revue/commit/0197d9bc5c5f58325d2cf427e5c77fb4396bcc1b))

## [3.3.0](https://github.com/hawk90/revue/compare/v3.2.2...v3.3.0) (2026-10-07)


### Features

* **masked-input:** handle typing, deleting and cursor keys ([718f963](https://github.com/hawk90/revue/commit/718f9638fbbaf5d9523aae2246ea31afb9634986))
* **selection-list:** handle the keys its help line lists ([718f963](https://github.com/hawk90/revue/commit/718f9638fbbaf5d9523aae2246ea31afb9634986))


### Bug Fixes

* **a11y:** clear the root when the root node is removed ([ec9276c](https://github.com/hawk90/revue/commit/ec9276c60486cf0a08d7495ff583a5b778347a63))
* **a11y:** move focus in document order ([ec9276c](https://github.com/hawk90/revue/commit/ec9276c60486cf0a08d7495ff583a5b778347a63))
* **alert:** keep the dismiss button's columns free of text ([1036190](https://github.com/hawk90/revue/commit/10361900ff9b7e41cbe05daf23fb35bf90cfbc69))
* **avatar:** keep the name-derived hue in the full 0..360 range ([1036190](https://github.com/hawk90/revue/commit/10361900ff9b7e41cbe05daf23fb35bf90cfbc69))
* **bidi:** compute directional runs ([ec9276c](https://github.com/hawk90/revue/commit/ec9276c60486cf0a08d7495ff583a5b778347a63))
* **border:** give zero-width chars no row in left and right titles ([718f963](https://github.com/hawk90/revue/commit/718f9638fbbaf5d9523aae2246ea31afb9634986))
* **candlechart:** fit the price axis to the Heikin-Ashi candles ([1036190](https://github.com/hawk90/revue/commit/10361900ff9b7e41cbe05daf23fb35bf90cfbc69))
* **clipboard:** sanitize and size-check MemoryClipboard content like the system one ([718f963](https://github.com/hawk90/revue/commit/718f9638fbbaf5d9523aae2246ea31afb9634986))
* **context:** make a ContextScope drop and provide into its own scope ([ec9276c](https://github.com/hawk90/revue/commit/ec9276c60486cf0a08d7495ff583a5b778347a63))
* **context:** register a Provider's value so use_context sees it ([ec9276c](https://github.com/hawk90/revue/commit/ec9276c60486cf0a08d7495ff583a5b778347a63))
* **devtools:** escape labels and action names in the time-travel export ([718f963](https://github.com/hawk90/revue/commit/718f9638fbbaf5d9523aae2246ea31afb9634986))
* **diff:** keep large-input matches in order so the diff is correct ([718f963](https://github.com/hawk90/revue/commit/718f9638fbbaf5d9523aae2246ea31afb9634986))
* **dock:** render the real dock areas instead of tab-less clones ([1036190](https://github.com/hawk90/revue/commit/10361900ff9b7e41cbe05daf23fb35bf90cfbc69))
* **dom:** clear the root when the root node is removed ([ec9276c](https://github.com/hawk90/revue/commit/ec9276c60486cf0a08d7495ff583a5b778347a63))
* **dom:** renumber the siblings left behind by remove ([ec9276c](https://github.com/hawk90/revue/commit/ec9276c60486cf0a08d7495ff583a5b778347a63))
* **dom:** return query matches in document order ([ec9276c](https://github.com/hawk90/revue/commit/ec9276c60486cf0a08d7495ff583a5b778347a63))
* **drag:** leave OverTarget when clear_targets drops the hovered target ([ec9276c](https://github.com/hawk90/revue/commit/ec9276c60486cf0a08d7495ff583a5b778347a63))
* **event:** match Shift+Tab bindings against the BackTab crossterm sends ([718f963](https://github.com/hawk90/revue/commit/718f9638fbbaf5d9523aae2246ea31afb9634986))
* **examples:** pass battery levels as percentages ([1036190](https://github.com/hawk90/revue/commit/10361900ff9b7e41cbe05daf23fb35bf90cfbc69))
* **focus:** honor restore_focus_on_release(false) when a FocusTrap is released ([718f963](https://github.com/hawk90/revue/commit/718f9638fbbaf5d9523aae2246ea31afb9634986))
* **focus:** stop at the trap's ends when loop_focus is off ([ec9276c](https://github.com/hawk90/revue/commit/ec9276c60486cf0a08d7495ff583a5b778347a63))
* **form:** let form fields read their colors from the stylesheet ([63a3a36](https://github.com/hawk90/revue/commit/63a3a36df84e7b4dcfed6545c47c42967f14c824))
* **gauge:** flag a low battery instead of a full one ([1036190](https://github.com/hawk90/revue/commit/10361900ff9b7e41cbe05daf23fb35bf90cfbc69))
* **gauge:** leave the Arc gauge empty at zero ([1036190](https://github.com/hawk90/revue/commit/10361900ff9b7e41cbe05daf23fb35bf90cfbc69))
* **hot-reload:** key watcher errors by message so they do not debounce each other ([718f963](https://github.com/hawk90/revue/commit/718f9638fbbaf5d9523aae2246ea31afb9634986))
* **i18n:** pluralize fallback text by the fallback locale's rule ([718f963](https://github.com/hawk90/revue/commit/718f9638fbbaf5d9523aae2246ea31afb9634986))
* **image:** give Kitty the pixel size of raw RGB/RGBA data ([1036190](https://github.com/hawk90/revue/commit/10361900ff9b7e41cbe05daf23fb35bf90cfbc69))
* **image:** load non-PNG images as RGBA instead of mislabelling them ([1036190](https://github.com/hawk90/revue/commit/10361900ff9b7e41cbe05daf23fb35bf90cfbc69))
* **image:** reject non-PNG data in from_png ([1036190](https://github.com/hawk90/revue/commit/10361900ff9b7e41cbe05daf23fb35bf90cfbc69))
* **image:** scale a zero-sized image to nothing ([1036190](https://github.com/hawk90/revue/commit/10361900ff9b7e41cbe05daf23fb35bf90cfbc69))
* **ime:** go back to Composing when the candidate list is cleared ([ec9276c](https://github.com/hawk90/revue/commit/ec9276c60486cf0a08d7495ff583a5b778347a63))
* **keymap:** parse s-tab as BackTab, not Shift + Tab ([718f963](https://github.com/hawk90/revue/commit/718f9638fbbaf5d9523aae2246ea31afb9634986))
* **keymap:** wait for more keys on a multi-key global binding ([718f963](https://github.com/hawk90/revue/commit/718f9638fbbaf5d9523aae2246ea31afb9634986))
* **markdown:** cross out ~~strikethrough~~ text ([1036190](https://github.com/hawk90/revue/commit/10361900ff9b7e41cbe05daf23fb35bf90cfbc69))
* **masked-input:** cut a set value to max_length ([718f963](https://github.com/hawk90/revue/commit/718f9638fbbaf5d9523aae2246ea31afb9634986))
* **masked-input:** draw a focused field's placeholder in grey ([718f963](https://github.com/hawk90/revue/commit/718f9638fbbaf5d9523aae2246ea31afb9634986))
* **modal:** center buttons by display width, not bytes ([1036190](https://github.com/hawk90/revue/commit/10361900ff9b7e41cbe05daf23fb35bf90cfbc69))
* **option_list:** leave out separators and groups outside the scroll window ([1036190](https://github.com/hawk90/revue/commit/10361900ff9b7e41cbe05daf23fb35bf90cfbc69))
* **option_list:** pad hints by display width, not bytes ([1036190](https://github.com/hawk90/revue/commit/10361900ff9b7e41cbe05daf23fb35bf90cfbc69))
* **presentation:** count no slides shown on the title slide ([1036190](https://github.com/hawk90/revue/commit/10361900ff9b7e41cbe05daf23fb35bf90cfbc69))
* **qrcode:** invert the code exactly once in every style ([1036190](https://github.com/hawk90/revue/commit/10361900ff9b7e41cbe05daf23fb35bf90cfbc69))
* **query:** count an offset in Query::is_empty ([718f963](https://github.com/hawk90/revue/commit/718f9638fbbaf5d9523aae2246ea31afb9634986))
* **render:** keep Clear and cursor ops in order in RenderBatch::optimize ([718f963](https://github.com/hawk90/revue/commit/718f9638fbbaf5d9523aae2246ea31afb9634986))
* **richlog:** keep the last page full when scrolled to the bottom ([1036190](https://github.com/hawk90/revue/commit/10361900ff9b7e41cbe05daf23fb35bf90cfbc69))
* **richlog:** toggle the selected visible entry, not the raw index ([1036190](https://github.com/hawk90/revue/commit/10361900ff9b7e41cbe05daf23fb35bf90cfbc69))
* **richtext:** show an unclosed [ as text instead of dropping the rest ([1036190](https://github.com/hawk90/revue/commit/10361900ff9b7e41cbe05daf23fb35bf90cfbc69))
* **router:** let a trailing * wildcard match the rest of the path ([718f963](https://github.com/hawk90/revue/commit/718f9638fbbaf5d9523aae2246ea31afb9634986))
* **router:** notify navigation listeners from go() ([718f963](https://github.com/hawk90/revue/commit/718f9638fbbaf5d9523aae2246ea31afb9634986))
* **selection-list:** keep the initial selection in range, sorted and capped ([718f963](https://github.com/hawk90/revue/commit/718f9638fbbaf5d9523aae2246ea31afb9634986))
* **splitter:** number dividers the same way for resizing and drawing ([1036190](https://github.com/hawk90/revue/commit/10361900ff9b7e41cbe05daf23fb35bf90cfbc69))
* **stepper:** number steps by the same rule in both orientations ([1036190](https://github.com/hawk90/revue/commit/10361900ff9b7e41cbe05daf23fb35bf90cfbc69))
* **style:** parse the second transition time as the delay ([718f963](https://github.com/hawk90/revue/commit/718f9638fbbaf5d9523aae2246ea31afb9634986))
* **timer:** let the stopwatch read its color from the stylesheet ([63a3a36](https://github.com/hawk90/revue/commit/63a3a36df84e7b4dcfed6545c47c42967f14c824))
* **timer:** show minutes in precise remaining time ([63a3a36](https://github.com/hawk90/revue/commit/63a3a36df84e7b4dcfed6545c47c42967f14c824))
* **toast_queue:** stack upward toasts inside the area ([1036190](https://github.com/hawk90/revue/commit/10361900ff9b7e41cbe05daf23fb35bf90cfbc69))
* **vim:** treat a leading 0 as LineStart, not a count digit ([718f963](https://github.com/hawk90/revue/commit/718f9638fbbaf5d9523aae2246ea31afb9634986))
* **worker:** apply the channel capacity to WorkerReceiver::send_command ([718f963](https://github.com/hawk90/revue/commit/718f9638fbbaf5d9523aae2246ea31afb9634986))

## [3.2.2](https://github.com/hawk90/revue/compare/v3.2.1...v3.2.2) (2026-10-07)


### Bug Fixes

* **command-palette:** fit the palette into very small areas ([f05ea36](https://github.com/hawk90/revue/commit/f05ea36135e5177038c9b888127d9f8e68c78d5d))
* **devtools:** clip long tab rows at the panel's right edge ([f05ea36](https://github.com/hawk90/revue/commit/f05ea36135e5177038c9b888127d9f8e68c78d5d))
* **devtools:** cut event details by display width, not by byte ([f05ea36](https://github.com/hawk90/revue/commit/f05ea36135e5177038c9b888127d9f8e68c78d5d))
* **devtools:** stop the tab row cursors at the bottom of the coordinate space ([f05ea36](https://github.com/hawk90/revue/commit/f05ea36135e5177038c9b888127d9f8e68c78d5d))
* **inspector:** keep the panel and the bounds highlight inside its area ([f05ea36](https://github.com/hawk90/revue/commit/f05ea36135e5177038c9b888127d9f8e68c78d5d))
* **inspector:** lay out the panel in tiny areas and at the coordinate edge ([f05ea36](https://github.com/hawk90/revue/commit/f05ea36135e5177038c9b888127d9f8e68c78d5d))
* **log-viewer:** detect timestamps without slicing inside a character ([f05ea36](https://github.com/hawk90/revue/commit/f05ea36135e5177038c9b888127d9f8e68c78d5d))
* **render:** clamp Buffer::resize to the limits Buffer::new enforces ([8e2ded4](https://github.com/hawk90/revue/commit/8e2ded41c9dfaa9a5bcc53e95c31a9d0c6daf35b))
* **render:** stop wide-character text at the edge of the coordinate space ([f05ea36](https://github.com/hawk90/revue/commit/f05ea36135e5177038c9b888127d9f8e68c78d5d))
* **render:** undo a mouse mode the backend failed to finish enabling ([8e2ded4](https://github.com/hawk90/revue/commit/8e2ded41c9dfaa9a5bcc53e95c31a9d0c6daf35b))
* **richlog:** render in zero-height areas ([f05ea36](https://github.com/hawk90/revue/commit/f05ea36135e5177038c9b888127d9f8e68c78d5d))
* **splitter:** place panes without coordinate overflow ([f05ea36](https://github.com/hawk90/revue/commit/f05ea36135e5177038c9b888127d9f8e68c78d5d))
* **style:** bound how far a var() value may expand ([8e2ded4](https://github.com/hawk90/revue/commit/8e2ded41c9dfaa9a5bcc53e95c31a9d0c6daf35b))
* **style:** reject transition seconds a Duration cannot hold ([8e2ded4](https://github.com/hawk90/revue/commit/8e2ded41c9dfaa9a5bcc53e95c31a9d0c6daf35b))
* **utils:** slice highlighted lines at byte offsets, not char indices ([8e2ded4](https://github.com/hawk90/revue/commit/8e2ded41c9dfaa9a5bcc53e95c31a9d0c6daf35b))
* **widget:** end a terminal tab at the right edge ([8e2ded4](https://github.com/hawk90/revue/commit/8e2ded41c9dfaa9a5bcc53e95c31a9d0c6daf35b))
* **widget:** look for a diagram label's closing bracket after its opening one ([8e2ded4](https://github.com/hawk90/revue/commit/8e2ded41c9dfaa9a5bcc53e95c31a9d0c6daf35b))

## [3.2.1](https://github.com/hawk90/revue/compare/v3.2.0...v3.2.1) (2026-10-07)


### Bug Fixes

* **border:** place titles without an i16 overflow ([d30ca3f](https://github.com/hawk90/revue/commit/d30ca3f966098019a618b91439a8b63e6a1608b2))
* **candlechart:** clamp scrolling past the end of the data ([d30ca3f](https://github.com/hawk90/revue/commit/d30ca3f966098019a618b91439a8b63e6a1608b2))
* **devtools:** keep the panel inside its area and size it without overflow ([d30ca3f](https://github.com/hawk90/revue/commit/d30ca3f966098019a618b91439a8b63e6a1608b2))
* **devtools:** render the panel in tiny areas ([d30ca3f](https://github.com/hawk90/revue/commit/d30ca3f966098019a618b91439a8b63e6a1608b2))
* **hot-reload:** check watched paths by component, not string prefix ([d30ca3f](https://github.com/hawk90/revue/commit/d30ca3f966098019a618b91439a8b63e6a1608b2))
* **log-viewer:** search by characters so multibyte text cannot panic ([d30ca3f](https://github.com/hawk90/revue/commit/d30ca3f966098019a618b91439a8b63e6a1608b2))
* **modal:** draw in areas too short for the frame ([d30ca3f](https://github.com/hawk90/revue/commit/d30ca3f966098019a618b91439a8b63e6a1608b2))
* **option-list:** navigate an empty list without underflow ([d30ca3f](https://github.com/hawk90/revue/commit/d30ca3f966098019a618b91439a8b63e6a1608b2))
* **profiler:** truncate names on a character boundary ([d30ca3f](https://github.com/hawk90/revue/commit/d30ca3f966098019a618b91439a8b63e6a1608b2))
* **render:** avoid overflow placing batched text ([d30ca3f](https://github.com/hawk90/revue/commit/d30ca3f966098019a618b91439a8b63e6a1608b2))
* **statusbar:** handle right sections wider than the area ([d30ca3f](https://github.com/hawk90/revue/commit/d30ca3f966098019a618b91439a8b63e6a1608b2))

## [3.2.0](https://github.com/hawk90/revue/compare/v3.1.2...v3.2.0) (2026-10-07)


### Features

* **widget:** implement Clone for every widget whose fields allow it ([4936514](https://github.com/hawk90/revue/commit/493651474e159fe0baa4dd976fa2e04912ea50a4))


### Bug Fixes

* **markdown:** keep inline content in place in headings ([285b4be](https://github.com/hawk90/revue/commit/285b4be1b7f20ceb7175ab082bc263839790382f))
* **markdown:** restore the text color after links and images ([285b4be](https://github.com/hawk90/revue/commit/285b4be1b7f20ceb7175ab082bc263839790382f))

## [3.1.2](https://github.com/hawk90/revue/compare/v3.1.1...v3.1.2) (2026-10-07)


### Bug Fixes

* **code-editor:** scroll the view by a page on PageUp and PageDown ([d82e702](https://github.com/hawk90/revue/commit/d82e702548668e680b74b6e391d22620566cb0d5))
* **textarea:** scroll the view by a page on PageUp and PageDown ([d82e702](https://github.com/hawk90/revue/commit/d82e702548668e680b74b6e391d22620566cb0d5))

## [3.1.1](https://github.com/hawk90/revue/compare/v3.1.0...v3.1.1) (2026-10-07)


### Bug Fixes

* **app:** shut down cleanly on SIGTERM ([276ac7e](https://github.com/hawk90/revue/commit/276ac7e81f27a3d4c10fe04921ecf2d74fd17a37))
* **code-editor:** keep the cursor line clear of the find and go-to-line boxes ([2a83727](https://github.com/hawk90/revue/commit/2a83727d98144f06bcf4756c4c283618bb1dc5c1))
* **code-editor:** page by the visible height ([2a83727](https://github.com/hawk90/revue/commit/2a83727d98144f06bcf4756c4c283618bb1dc5c1))
* **terminal:** issue each restore command on its own ([276ac7e](https://github.com/hawk90/revue/commit/276ac7e81f27a3d4c10fe04921ecf2d74fd17a37))
* **terminal:** restore the terminal once so panic output survives ([276ac7e](https://github.com/hawk90/revue/commit/276ac7e81f27a3d4c10fe04921ecf2d74fd17a37))

## [3.1.0](https://github.com/hawk90/revue/compare/v3.0.1...v3.1.0) (2026-10-07)


### Features

* **app:** turn on stylesheet hot reload with REVUE_HOT_RELOAD ([1c2ff82](https://github.com/hawk90/revue/commit/1c2ff824506734dbd7e87322a20b4e6bf61bc13a))


### Bug Fixes

* **app:** rebuild the stylesheet from its sources on hot reload ([1c2ff82](https://github.com/hawk90/revue/commit/1c2ff824506734dbd7e87322a20b4e6bf61bc13a))
* **cli:** watch and restart the app in revue dev ([1c2ff82](https://github.com/hawk90/revue/commit/1c2ff824506734dbd7e87322a20b4e6bf61bc13a))

## [3.0.1](https://github.com/hawk90/revue/compare/v3.0.0...v3.0.1) (2026-10-06)


### Bug Fixes

* **cli:** make revue new generate projects that build on revue 3.0 ([#745](https://github.com/hawk90/revue/issues/745)) ([3f0976d](https://github.com/hawk90/revue/commit/3f0976ddf337d9b0ee86965d7bf601e4541f8422))

## [3.0.0](https://github.com/hawk90/revue/compare/v2.77.0...v3.0.0) (2026-10-06)


### ⚠ BREAKING CHANGES

* **app:** AppBuilder::dom_from_render and AppBuilder::css_layout default to true. Stylesheet rules written for widgets below the root now take effect, a node's CSS background fills its box, :hover follows the pointer and a left click moves :focus. A custom container that paints children with child.render(ctx) instead of ctx.render_child(..) gives them no DOM node. To keep 2.x behavior, build with `.dom_from_render(false).css_layout(false)`; `.css_layout(false)` alone keeps CSS paint properties and drops box properties.
* **layout:** stacks size unsized children to their content by default. `vstack().child(Text::new("a")).child(Text::new("b"))` now puts "b" on the row under "a" instead of halfway down the screen. A layout that relied on the spread and whose body is itself content-sized (text, a bordered box of text) should add the body with `child_flex(body, 1.0)`. Call `.content_sized(false)` on a stack to keep the 2.x equal shares.
* **mermaid:** DiagramColors.node_fg is now Option<Color>; wrap direct assignments in Some(..).
* **procmon:** ProcColors.name is now Option<Color>; wrap direct assignments in Some(..).
* **presentation:** Slide.content_color is now Option<Color>; wrap direct assignments in Some(..). The `Slide::content_color(c)` builder is unchanged.
* **datetimepicker:** DateTimePicker.field_fg is now Option<Color>; wrap direct assignments in Some(..), or use the new `.field_color(c)` builder.
* **devtools:** devtools::enable_devtools, disable_devtools, is_devtools_enabled and toggle_devtools are removed. Use App::enable_devtools, App::disable_devtools, App::is_devtools_enabled and App::toggle_devtools instead.
* **render:** RenderContext::child_ctx_with_overflow is removed. Use RenderContext::render_child_with_overflow, which clips to the container's box and registers the child in the DOM.

### Features

* **datetimepicker:** add a builder for the field color ([cca5bae](https://github.com/hawk90/revue/commit/cca5bae5c69ac5606c89708321ded2c55b3259ca))
* **input:** measure input, checkbox, switch, radio, rating and slider ([201379e](https://github.com/hawk90/revue/commit/201379e4f8a47aec5dba57a116b65d74dbc9f0dc))
* **layout:** share leftover space among children that fill the main axis ([201379e](https://github.com/hawk90/revue/commit/201379e4f8a47aec5dba57a116b65d74dbc9f0dc))
* **layout:** size content-sized stack children with their CSS box ([a47399f](https://github.com/hawk90/revue/commit/a47399f11eb9f55db006e7cc2d2b758033b4870d))
* **layout:** size stack children to their content by default ([0568ecd](https://github.com/hawk90/revue/commit/0568ecd5b2827bcd946469e2d6da0b66974216a8))
* **render:** let a container read its children's computed styles ([a47399f](https://github.com/hawk90/revue/commit/a47399f11eb9f55db006e7cc2d2b758033b4870d))
* **widget:** forward measure through single-child wrappers ([201379e](https://github.com/hawk90/revue/commit/201379e4f8a47aec5dba57a116b65d74dbc9f0dc))
* **widget:** let widgets say which axes they fill ([201379e](https://github.com/hawk90/revue/commit/201379e4f8a47aec5dba57a116b65d74dbc9f0dc))
* **widget:** measure alerts, callouts, cards, digits and other multi-row widgets ([201379e](https://github.com/hawk90/revue/commit/201379e4f8a47aec5dba57a116b65d74dbc9f0dc))
* **widget:** measure buttons, badges and tags ([201379e](https://github.com/hawk90/revue/commit/201379e4f8a47aec5dba57a116b65d74dbc9f0dc))
* **widget:** measure links, breadcrumbs, rich text and status indicators ([201379e](https://github.com/hawk90/revue/commit/201379e4f8a47aec5dba57a116b65d74dbc9f0dc))
* **widget:** measure progress, spinner, divider, gauge and sparkline ([201379e](https://github.com/hawk90/revue/commit/201379e4f8a47aec5dba57a116b65d74dbc9f0dc))


### Bug Fixes

* **app:** lay out the render-built DOM in the frame that built it ([54fa53e](https://github.com/hawk90/revue/commit/54fa53eb8e501edb52ed38802057c48272ad8952))
* **css:** resolve var() inside multi-token values ([5e6be5f](https://github.com/hawk90/revue/commit/5e6be5fb28d7e959f8801aab3ea6499d9417d586))
* **deps:** update rust crate colored to v3 ([#736](https://github.com/hawk90/revue/issues/736)) ([1e037c7](https://github.com/hawk90/revue/commit/1e037c7d10fa2e9ce3cff9753b934776becfd8c1))
* **deps:** update rust crate handlebars to v6 ([#737](https://github.com/hawk90/revue/issues/737)) ([5441583](https://github.com/hawk90/revue/commit/544158340245da99a93441c7ef47abe7a4cfec55))
* **deps:** update rust crate notify to v8 ([#738](https://github.com/hawk90/revue/issues/738)) ([3e73f0a](https://github.com/hawk90/revue/commit/3e73f0aa9bc910c5c60bc368dff7ae24e74a6aed))
* **deps:** update rust crate toml to v1 ([#739](https://github.com/hawk90/revue/issues/739)) ([c9258c3](https://github.com/hawk90/revue/commit/c9258c3e8bd2b649ea2f4b598345d0f0c4947421))
* **deps:** update rust crate ureq to v3 ([#740](https://github.com/hawk90/revue/issues/740)) ([d23900b](https://github.com/hawk90/revue/commit/d23900bb597d525176a55160c1ac43a11b6d26ae))
* **examples:** correct stylesheets that never applied ([54fa53e](https://github.com/hawk90/revue/commit/54fa53eb8e501edb52ed38802057c48272ad8952))
* **examples:** give stack bodies child_flex under content sizing ([0568ecd](https://github.com/hawk90/revue/commit/0568ecd5b2827bcd946469e2d6da0b66974216a8))
* **layout:** reserve nested stacks' CSS spacing ([5e6be5f](https://github.com/hawk90/revue/commit/5e6be5fb28d7e959f8801aab3ea6499d9417d586))
* **layout:** size wrapped rows by their content ([5e6be5f](https://github.com/hawk90/revue/commit/5e6be5fb28d7e959f8801aab3ea6499d9417d586))
* **templates:** style the counter and form borders through the view ([54fa53e](https://github.com/hawk90/revue/commit/54fa53eb8e501edb52ed38802057c48272ad8952))


### Code Refactoring

* **datetimepicker:** make DateTimePicker.field_fg an Option&lt;Color&gt; ([cca5bae](https://github.com/hawk90/revue/commit/cca5bae5c69ac5606c89708321ded2c55b3259ca))
* **devtools:** remove the deprecated global devtools functions ([32b6ef0](https://github.com/hawk90/revue/commit/32b6ef023ebffd1d33e1b947df795de6bed79616))
* **mermaid:** make DiagramColors.node_fg an Option&lt;Color&gt; ([cca5bae](https://github.com/hawk90/revue/commit/cca5bae5c69ac5606c89708321ded2c55b3259ca))
* **presentation:** make Slide.content_color an Option&lt;Color&gt; ([cca5bae](https://github.com/hawk90/revue/commit/cca5bae5c69ac5606c89708321ded2c55b3259ca))
* **procmon:** make ProcColors.name an Option&lt;Color&gt; ([cca5bae](https://github.com/hawk90/revue/commit/cca5bae5c69ac5606c89708321ded2c55b3259ca))
* **render:** remove RenderContext::child_ctx_with_overflow ([32b6ef0](https://github.com/hawk90/revue/commit/32b6ef023ebffd1d33e1b947df795de6bed79616))

## [2.77.0](https://github.com/hawk90/revue/compare/v2.76.1...v2.77.0) (2026-10-06)


### Features

* **datetimepicker:** implement Clone ([#723](https://github.com/hawk90/revue/issues/723)) ([8966f0f](https://github.com/hawk90/revue/commit/8966f0f1d056f90f604fdb90928f1d38a2a2ca19))


### Bug Fixes

* **aistream:** place wide-character text by terminal columns ([e144a42](https://github.com/hawk90/revue/commit/e144a4244f9d17206a0071c6daf161c20d2ee112))
* **canvas:** place wide-character text by terminal columns ([e144a42](https://github.com/hawk90/revue/commit/e144a4244f9d17206a0071c6daf161c20d2ee112))
* **code-editor:** scroll vertically to keep the cursor visible ([e62c370](https://github.com/hawk90/revue/commit/e62c370f9dcab42871a38f89765520690f7df0e1))
* **collapsible:** place wide-character text by terminal columns ([e144a42](https://github.com/hawk90/revue/commit/e144a4244f9d17206a0071c6daf161c20d2ee112))
* **datagrid:** map dragged columns through display order ([8de03a3](https://github.com/hawk90/revue/commit/8de03a35427f8cbd92107348c22949dd38b8d0a5))
* **datagrid:** reorder columns from the keyboard through display order ([8de03a3](https://github.com/hawk90/revue/commit/8de03a35427f8cbd92107348c22949dd38b8d0a5))
* **datagrid:** size columns with the real gutter width ([8de03a3](https://github.com/hawk90/revue/commit/8de03a35427f8cbd92107348c22949dd38b8d0a5))
* **examples:** count form validation errors correctly ([d3b8432](https://github.com/hawk90/revue/commit/d3b8432f6c5aa7980ad6a2256b85707f93bc3f4a))
* **examples:** draw ide notifications at the bottom right ([d3b8432](https://github.com/hawk90/revue/commit/d3b8432f6c5aa7980ad6a2256b85707f93bc3f4a))
* **examples:** keep todo selection on a visible item ([d3b8432](https://github.com/hawk90/revue/commit/d3b8432f6c5aa7980ad6a2256b85707f93bc3f4a))
* **markdown-presentation:** size the title separator by display width ([e144a42](https://github.com/hawk90/revue/commit/e144a4244f9d17206a0071c6daf161c20d2ee112))
* **markdown:** render figlet headings again ([f7c14c6](https://github.com/hawk90/revue/commit/f7c14c6c0173d6cd121ef3c7dd0131f4e05ec189))
* **markdown:** render the table of contents again ([f7c14c6](https://github.com/hawk90/revue/commit/f7c14c6c0173d6cd121ef3c7dd0131f4e05ec189))
* **presentation:** place wide-character text by terminal columns ([e144a42](https://github.com/hawk90/revue/commit/e144a4244f9d17206a0071c6daf161c20d2ee112))
* **statusbar:** place wide-character key hints by terminal columns ([e144a42](https://github.com/hawk90/revue/commit/e144a4244f9d17206a0071c6daf161c20d2ee112))
* **textarea:** scroll vertically to keep the cursor visible ([e62c370](https://github.com/hawk90/revue/commit/e62c370f9dcab42871a38f89765520690f7df0e1))
* **transition:** give wide glyphs their continuation cell ([e144a42](https://github.com/hawk90/revue/commit/e144a4244f9d17206a0071c6daf161c20d2ee112))

## [2.76.1](https://github.com/hawk90/revue/compare/v2.76.0...v2.76.1) (2026-10-06)


### Bug Fixes

* **widget:** clip Chart data outside fixed axis bounds instead of panicking ([a890423](https://github.com/hawk90/revue/commit/a8904238ed421aa695888c6c198201b9a136e9bf))
* **widget:** draw BoxPlot horizontally when horizontal() is set ([a890423](https://github.com/hawk90/revue/commit/a8904238ed421aa695888c6c198201b9a136e9bf))
* **widget:** draw Chart lines with Braille dots when braille() is set ([a890423](https://github.com/hawk90/revue/commit/a8904238ed421aa695888c6c198201b9a136e9bf))
* **widget:** draw Histogram bars sideways when horizontal() is set ([a890423](https://github.com/hawk90/revue/commit/a8904238ed421aa695888c6c198201b9a136e9bf))
* **widget:** draw Markdown inline code in code_fg ([a890423](https://github.com/hawk90/revue/commit/a8904238ed421aa695888c6c198201b9a136e9bf))
* **widget:** draw the median notch on notched BoxPlots ([a890423](https://github.com/hawk90/revue/commit/a8904238ed421aa695888c6c198201b9a136e9bf))
* **widget:** draw the Notification action label in NotificationCenter ([a890423](https://github.com/hawk90/revue/commit/a8904238ed421aa695888c6c198201b9a136e9bf))
* **widget:** keep Diagram arrows with their nodes under a title ([a890423](https://github.com/hawk90/revue/commit/a8904238ed421aa695888c6c198201b9a136e9bf))
* **widget:** keep NumberInput within the width set by width() ([a890423](https://github.com/hawk90/revue/commit/a8904238ed421aa695888c6c198201b9a136e9bf))
* **widget:** keep RangePicker dates within min_date and max_date ([a890423](https://github.com/hawk90/revue/commit/a8904238ed421aa695888c6c198201b9a136e9bf))
* **widget:** lay out Diagram nodes in the direction() asked for ([a890423](https://github.com/hawk90/revue/commit/a8904238ed421aa695888c6c198201b9a136e9bf))
* **widget:** line HeatMap labels up with their cells ([a890423](https://github.com/hawk90/revue/commit/a8904238ed421aa695888c6c198201b9a136e9bf))
* **widget:** make DataGrid header clicks hit the column drawn there ([a890423](https://github.com/hawk90/revue/commit/a8904238ed421aa695888c6c198201b9a136e9bf))
* **widget:** make Digits leading_zeros(false) pad with blanks ([a890423](https://github.com/hawk90/revue/commit/a8904238ed421aa695888c6c198201b9a136e9bf))
* **widget:** make DropZone hover_color() color an accepting hover ([a890423](https://github.com/hawk90/revue/commit/a8904238ed421aa695888c6c198201b9a136e9bf))
* **widget:** paint HttpClient URL bar and method badge backgrounds ([a890423](https://github.com/hawk90/revue/commit/a8904238ed421aa695888c6c198201b9a136e9bf))
* **widget:** render Presentation slide transitions ([a890423](https://github.com/hawk90/revue/commit/a8904238ed421aa695888c6c198201b9a136e9bf))
* **widget:** restore the # marker on Markdown headings ([a890423](https://github.com/hawk90/revue/commit/a8904238ed421aa695888c6c198201b9a136e9bf))
* **widget:** show RangePicker start and end times with show_time(true) ([a890423](https://github.com/hawk90/revue/commit/a8904238ed421aa695888c6c198201b9a136e9bf))
* **widget:** show slide 0 after the Presentation title slide ([a890423](https://github.com/hawk90/revue/commit/a8904238ed421aa695888c6c198201b9a136e9bf))
* **widget:** show the elevated Card's drop shadow beside its border ([a890423](https://github.com/hawk90/revue/commit/a8904238ed421aa695888c6c198201b9a136e9bf))
* **widget:** show the Presentation timer in the footer ([a890423](https://github.com/hawk90/revue/commit/a8904238ed421aa695888c6c198201b9a136e9bf))

## [2.76.0](https://github.com/hawk90/revue/compare/v2.75.0...v2.76.0) (2026-10-05)


### Features

* **border:** read border-style and border-color from CSS ([#617](https://github.com/hawk90/revue/issues/617)) ([3df2174](https://github.com/hawk90/revue/commit/3df2174c7b65f240ab2b6ddce95cff59ed0b91c7))
* **build:** raise the MSRV to 1.88, fix the HOME test race, and clear the workflow deprecations ([#678](https://github.com/hawk90/revue/issues/678)) ([a590054](https://github.com/hawk90/revue/commit/a5900548273d7fb27598a0576a67de76f14e87b5))
* **card:** read border and background from CSS ([#618](https://github.com/hawk90/revue/issues/618)) ([19c6bcc](https://github.com/hawk90/revue/commit/19c6bcc6ba52f2437be357530843e3d96fdee5fe))
* **data:** let List and Table rows read color from CSS ([#623](https://github.com/hawk90/revue/issues/623)) ([60a52f6](https://github.com/hawk90/revue/commit/60a52f665d04409a69f3a1f7c1af3afbfca4b116))
* **data:** wire the viewers' base rows, mark the syntax-colored ones deliberate ([#640](https://github.com/hawk90/revue/issues/640)) ([8941dde](https://github.com/hawk90/revue/commit/8941dde5c44830ded5785f22fe6b232ac793559f))
* **display:** wire Avatar, BigText, Progress and Digits to CSS ([#626](https://github.com/hawk90/revue/issues/626)) ([22926b7](https://github.com/hawk90/revue/commit/22926b790c7aa486d7ac310aeb4f9aae0ba74321))
* **display:** wire Skeleton, StatusIndicator and EmptyState ([#627](https://github.com/hawk90/revue/issues/627)) ([bb86ab1](https://github.com/hawk90/revue/commit/bb86ab177dd099bdd80e9b555723ce6d7baacdf7))
* **dom:** carry a widget's declared disabled state onto its node ([#612](https://github.com/hawk90/revue/issues/612)) ([00142dd](https://github.com/hawk90/revue/commit/00142dd9c4758b9926e0b5c997a04b8c1073885a))
* **dom:** hit-test the painted frame, and drive :hover and :focus from the mouse ([#609](https://github.com/hawk90/revue/issues/609)) ([a9465ca](https://github.com/hawk90/revue/commit/a9465ca03f3af285a4e574cd46074fe8395964b1))
* **event:** move `:focus` with Tab and Shift+Tab ([#648](https://github.com/hawk90/revue/issues/648)) ([41a313b](https://github.com/hawk90/revue/commit/41a313b90a7f8e713243023087d502beed1147a9))
* **feedback:** let Alert and Tooltip read color from CSS ([#624](https://github.com/hawk90/revue/issues/624)) ([604ecc6](https://github.com/hawk90/revue/commit/604ecc656f342c76826bed4984d8cbfa94826726))
* **form:** let Form read color from CSS ([#632](https://github.com/hawk90/revue/issues/632)) ([3cb1ad4](https://github.com/hawk90/revue/commit/3cb1ad46e38ba6709728d30b546e8c9c6ec94048))
* **input:** wire Autocomplete, Combobox and CommandPalette to CSS ([#638](https://github.com/hawk90/revue/issues/638)) ([5184f79](https://github.com/hawk90/revue/commit/5184f79db11539775d666050b504b44d06bdb28e))
* **input:** wire SearchBar and Stepper to CSS ([#635](https://github.com/hawk90/revue/issues/635)) ([3aa8c1e](https://github.com/hawk90/revue/commit/3aa8c1eb5a4484a980ac77e057e6b21e47cbb8ae))
* **layout:** let a stack size its children to their content ([#687](https://github.com/hawk90/revue/issues/687)) ([4c61425](https://github.com/hawk90/revue/commit/4c614256929ace121eed5f74a6a2000e51ca485d))
* **layout:** wire ScrollView and Splitter to CSS ([#634](https://github.com/hawk90/revue/issues/634)) ([beb4c57](https://github.com/hawk90/revue/commit/beb4c571de0da3babe74b21ff06a4a60d982b17f))
* **text:** read the text properties the cascade already computed ([#616](https://github.com/hawk90/revue/issues/616)) ([2816a3d](https://github.com/hawk90/revue/commit/2816a3d6b27cc4c5ee67059bdb368a2a7431ffef))
* **widget:** give every widget that reports meta a way to fill it in ([#622](https://github.com/hawk90/revue/issues/622)) ([f5c9e5c](https://github.com/hawk90/revue/commit/f5c9e5c9e74935a6d94084d7294532c64397e740))
* **widget:** let the stylesheet outrank a widget's disabled colors ([#613](https://github.com/hawk90/revue/issues/613)) ([d6381c0](https://github.com/hawk90/revue/commit/d6381c0fd597b715a55939c6006b818ba771c4d7))
* **widget:** wire Breadcrumb, Pagination, Tabs and Toast to CSS ([#629](https://github.com/hawk90/revue/issues/629)) ([3a64a42](https://github.com/hawk90/revue/commit/3a64a42f2190da0b4ecce10aed9f503c29c8aab8))
* **widget:** wire Callout and MenuBar, mark Timeline deliberate ([#630](https://github.com/hawk90/revue/issues/630)) ([28e1ffc](https://github.com/hawk90/revue/commit/28e1ffcd74f9d0ab442dd47c9e3fc804e8190f94))
* **widget:** wire Collapsible, ContextMenu, Popover and Sidebar to CSS ([#631](https://github.com/hawk90/revue/issues/631)) ([723ab0f](https://github.com/hawk90/revue/commit/723ab0fc2675619fdc4cd151be8ed6166ee6da05))
* **widget:** wire QrCode, ToastQueue and the transitions; exclude computed gradients ([#642](https://github.com/hawk90/revue/issues/642)) ([479b0a5](https://github.com/hawk90/revue/commit/479b0a53b05bbf7ff183c13537f9eac8182751ba))
* **widget:** wire Resizable, MaskedInput and ErrorBoundary to CSS ([#637](https://github.com/hawk90/revue/issues/637)) ([12667e8](https://github.com/hawk90/revue/commit/12667e8d19b245e816e3d73c0e3e480d35d32f26))
* **widget:** wire seven input and navigation widgets to CSS ([#628](https://github.com/hawk90/revue/issues/628)) ([ffbc85a](https://github.com/hawk90/revue/commit/ffbc85a7895b0f34e3af85b883b6bc3037f37ea5))
* **widget:** wire TextArea, Timer, VirtualList and SortableList to CSS ([#641](https://github.com/hawk90/revue/issues/641)) ([ad4bc66](https://github.com/hawk90/revue/commit/ad4bc66bd9acdeb48ede72db6d93ffeb611b4904))
* **widget:** wire the developer tools' chrome to CSS ([#645](https://github.com/hawk90/revue/issues/645)) ([5f17f0f](https://github.com/hawk90/revue/commit/5f17f0ff8622a41bbe78bf08360a1b878c23153a))
* **widget:** wire the full-screen widgets and RichText to CSS ([#644](https://github.com/hawk90/revue/issues/644)) ([0048004](https://github.com/hawk90/revue/commit/0048004e017b2b98e2e41f71f7f5912fb84d22b4))
* **widget:** wire the last data widgets and charts to CSS ([#646](https://github.com/hawk90/revue/issues/646)) ([6a52cc2](https://github.com/hawk90/revue/commit/6a52cc2952bf5d6f0e69e0f8ff089414737e52ad))
* **widget:** wire the last four widgets to CSS ([#647](https://github.com/hawk90/revue/issues/647)) ([81c7ef3](https://github.com/hawk90/revue/commit/81c7ef32c4c4637601ce752b67d56e3eb07ed6c3))
* **widget:** wire the pickers and the file browsers to CSS ([#643](https://github.com/hawk90/revue/issues/643)) ([d14d444](https://github.com/hawk90/revue/commit/d14d444f80394ab37b7e30b73fb69f293e4b741e))
* **widget:** wire the single-color charts, Gauge, Modal, Select and StatusBar ([#639](https://github.com/hawk90/revue/issues/639)) ([c85a8a7](https://github.com/hawk90/revue/commit/c85a8a7c931650793e885919691a41726ec2b9ce))
* **widget:** wire Tree, Calendar and NotificationCenter to CSS ([#636](https://github.com/hawk90/revue/issues/636)) ([2b9ada5](https://github.com/hawk90/revue/commit/2b9ada5e72bd5d52f8eb2bdb6733855a2d71b056))


### Bug Fixes

* **ci:** unbreak the feature-combinations job on main ([#665](https://github.com/hawk90/revue/issues/665)) ([3f1b982](https://github.com/hawk90/revue/commit/3f1b9820e53ae4381ecc84bb5f44947b595bb610))
* **code-editor:** index lines by chars and draw them in columns ([#710](https://github.com/hawk90/revue/issues/710)) ([713c2de](https://github.com/hawk90/revue/commit/713c2de9f12f8275fc2416f45b251a7e7ebb5390))
* **css:** let descendant and general-sibling selectors match past one step ([#614](https://github.com/hawk90/revue/issues/614)) ([6296d7c](https://github.com/hawk90/revue/commit/6296d7c19498fd7e6cdf53930dd9526707f4fa66))
* **deps:** update non-major dependencies ([#713](https://github.com/hawk90/revue/issues/713)) ([9a5c0c5](https://github.com/hawk90/revue/commit/9a5c0c58a85b529ab2df6253afa84440a468538c))
* **docs:** repair the intra-doc links that broke every CD docs build ([#707](https://github.com/hawk90/revue/issues/707)) ([b53f102](https://github.com/hawk90/revue/commit/b53f1024b5396876ec9612e20cc865d1f7930424))
* **dom:** re-run the cascade when something below a clean node changes ([#611](https://github.com/hawk90/revue/issues/611)) ([ea6c026](https://github.com/hawk90/revue/commit/ea6c026342e4b282b8c4233af8d1321a3cdfbae2))
* **examples:** redraw animations and the status pulse on Event::Tick ([#689](https://github.com/hawk90/revue/issues/689)) ([bb87647](https://github.com/hawk90/revue/commit/bb876479743365f5981764d81a3253e65c49ab42))
* **examples:** size fixed rows in stack layouts (group 3) ([#683](https://github.com/hawk90/revue/issues/683)) ([8e169d5](https://github.com/hawk90/revue/commit/8e169d5515f3ceb3a0ba91d66b54717cbe86e1e2))
* **examples:** size fixed-height stack children in seven examples ([#681](https://github.com/hawk90/revue/issues/681)) ([2986ab0](https://github.com/hawk90/revue/commit/2986ab0a2b8a3d08693ad89a7902d80afdac401b))
* **examples:** size the stack children the tab examples assumed were content-sized ([#682](https://github.com/hawk90/revue/issues/682)) ([8ea11d8](https://github.com/hawk90/revue/commit/8ea11d8a2c5410ece9273ff2993a2ba90443e8cb))
* **input:** lay out Input and TextArea text in terminal columns ([#695](https://github.com/hawk90/revue/issues/695)) ([f053ec3](https://github.com/hawk90/revue/commit/f053ec3758cdc31837e52e95299a31503db2ffcf))
* **input:** lay out SearchBar, Autocomplete, Form, dialog and MaskedInput text in columns ([#711](https://github.com/hawk90/revue/issues/711)) ([4f077ed](https://github.com/hawk90/revue/commit/4f077ed2059f250850d3179220a34d8652458799))
* **layout:** give Layers' children DOM nodes, wire Accordion to CSS ([#633](https://github.com/hawk90/revue/issues/633)) ([b60d5fb](https://github.com/hawk90/revue/commit/b60d5fb1355d5a27faf403bba62bbf77cda1882e))
* **render:** `sub_ctx` keeps the node's style, not just its clip ([#657](https://github.com/hawk90/revue/issues/657)) ([3fe38f4](https://github.com/hawk90/revue/commit/3fe38f4130c0e0b7cfa7f0fcca35068d55a79089))
* **render:** a background fills its box, not just the glyphs ([#676](https://github.com/hawk90/revue/issues/676)) ([ccfc552](https://github.com/hawk90/revue/commit/ccfc5525bf9e379b570550e25c2e5c97b20fa323))
* **render:** clip children to the container's box, not their own ([#619](https://github.com/hawk90/revue/issues/619)) ([8d8f058](https://github.com/hawk90/revue/commit/8d8f0587fef1e0eff56a9732227ac0783f862c8c))
* **render:** emit each OSC 8 hyperlink as one run around its text ([#692](https://github.com/hawk90/revue/issues/692)) ([7f603ed](https://github.com/hawk90/revue/commit/7f603edba6dbaa4cf997840063235299fe7ab276))
* **style:** ignore CSS comments before and inside selectors ([b029fc9](https://github.com/hawk90/revue/commit/b029fc98722781bfa9976ae13195d35b26a8dabf))
* **style:** keep the byte after a CSS comment that closes near the end ([b029fc9](https://github.com/hawk90/revue/commit/b029fc98722781bfa9976ae13195d35b26a8dabf))
* **style:** let a stylesheet say `border-style: none` and mean it ([#654](https://github.com/hawk90/revue/issues/654)) ([a09f59d](https://github.com/hawk90/revue/commit/a09f59d25f80d67b6b1ae7ead85a678fd38265a0))
* **style:** let a stylesheet say `gap: 0` and mean it ([#653](https://github.com/hawk90/revue/issues/653)) ([324b3c7](https://github.com/hawk90/revue/commit/324b3c7246b8fd8f522e8d8368e8c0a01d71bf4c))
* **widget:** a named color outranks the stylesheet (batches 2 and 3) ([#658](https://github.com/hawk90/revue/issues/658)) ([0c71724](https://github.com/hawk90/revue/commit/0c717247af20f8451b110edccb5cf0d0fcd2c8d2))
* **widget:** a named color outranks the stylesheet in Divider, Skeleton, Tag, Breadcrumb ([#656](https://github.com/hawk90/revue/issues/656)) ([1ad50a3](https://github.com/hawk90/revue/commit/1ad50a36c5e7afc33bde2d06c93579d9809531f5))
* **widget:** a named color outranks the stylesheet in Presentation and MarkdownPresentation ([#663](https://github.com/hawk90/revue/issues/663)) ([1599fc7](https://github.com/hawk90/revue/commit/1599fc7d3afc904b31da4e93e203add5f092aee1))
* **widget:** a named color outranks the stylesheet in Resizable, VirtualList, SortableList, Pagination ([#661](https://github.com/hawk90/revue/issues/661)) ([facef90](https://github.com/hawk90/revue/commit/facef9060dcb3f78f53a718bb549fe2bd0dc4a49))
* **widget:** a named color outranks the stylesheet in SearchBar, Autocomplete, Collapsible, Splitter ([#660](https://github.com/hawk90/revue/issues/660)) ([7014245](https://github.com/hawk90/revue/commit/7014245c0f9b96774f84d2ea3372b83b77f514b1))
* **widget:** a named color outranks the stylesheet in ZenMode, QrCode, AiStream, Terminal ([#662](https://github.com/hawk90/revue/issues/662)) ([64d5d28](https://github.com/hawk90/revue/commit/64d5d28bbc1a7d9206feae91c25045867cee0739))
* **widget:** accept canonicalized Windows paths in FilePicker ([#708](https://github.com/hawk90/revue/issues/708)) ([5fde1a8](https://github.com/hawk90/revue/commit/5fde1a8c923ca4baa86a7d40f19a25192c7d31c4))
* **widget:** an explicit `.align(Left)` outranks an inherited `text-align` ([#655](https://github.com/hawk90/revue/issues/655)) ([2ab8a1c](https://github.com/hawk90/revue/commit/2ab8a1ce2c0d1f57c0a4cbccd93a208465eb9df8))
* **widget:** bound CsvViewer parsing to 100k rows and 1k columns ([b029fc9](https://github.com/hawk90/revue/commit/b029fc98722781bfa9976ae13195d35b26a8dabf))
* **widget:** braille Line terminates on fractional endpoints and clips off-grid dots ([d4feac0](https://github.com/hawk90/revue/commit/d4feac0b7e1757b752ffba69f7f7874d639ba369))
* **widget:** BrailleGrid::composite_layer places cells by position ([d4feac0](https://github.com/hawk90/revue/commit/d4feac0b7e1757b752ffba69f7f7874d639ba369))
* **widget:** Breadcrumb collapses by its real width, and only when it hides something ([d4feac0](https://github.com/hawk90/revue/commit/d4feac0b7e1757b752ffba69f7f7874d639ba369))
* **widget:** close the border after a titled box's title is cut ([d4feac0](https://github.com/hawk90/revue/commit/d4feac0b7e1757b752ffba69f7f7874d639ba369))
* **widget:** count Autocomplete cursor and min_chars in characters ([d4feac0](https://github.com/hawk90/revue/commit/d4feac0b7e1757b752ffba69f7f7874d639ba369))
* **widget:** DebugOverlay panel title, bounds and default capacities ([d4feac0](https://github.com/hawk90/revue/commit/d4feac0b7e1757b752ffba69f7f7874d639ba369))
* **widget:** don't panic rendering a zero-width DataGrid column ([a238a98](https://github.com/hawk90/revue/commit/a238a989b210c06a5139f272c6dd3f1aafc938bb))
* **widget:** draw Digits glyph rows together and pad after the sign ([d4feac0](https://github.com/hawk90/revue/commit/d4feac0b7e1757b752ffba69f7f7874d639ba369))
* **widget:** draw PieChart round and keep its labels on screen ([a238a98](https://github.com/hawk90/revue/commit/a238a989b210c06a5139f272c6dd3f1aafc938bb))
* **widget:** draw RangePicker's highlight backgrounds after the text ([d4feac0](https://github.com/hawk90/revue/commit/d4feac0b7e1757b752ffba69f7f7874d639ba369))
* **widget:** draw the text of a borderless Tooltip ([28a8d20](https://github.com/hawk90/revue/commit/28a8d2096679c7f53c10c91261e55405cee6867d))
* **widget:** draw the Tooltip arrow when no overlay layer is available ([28a8d20](https://github.com/hawk90/revue/commit/28a8d2096679c7f53c10c91261e55405cee6867d))
* **widget:** draw vertical BarChart bars under their values ([a238a98](https://github.com/hawk90/revue/commit/a238a989b210c06a5139f272c6dd3f1aafc938bb))
* **widget:** DrawContext::partial_bar draws a full block when the fraction rounds up ([d4feac0](https://github.com/hawk90/revue/commit/d4feac0b7e1757b752ffba69f7f7874d639ba369))
* **widget:** export DiagramColors and DiagramDirection ([d4feac0](https://github.com/hawk90/revue/commit/d4feac0b7e1757b752ffba69f7f7874d639ba369))
* **widget:** give Splitter's last pane its full width ([d4feac0](https://github.com/hawk90/revue/commit/d4feac0b7e1757b752ffba69f7f7874d639ba369))
* **widget:** highlight fenced Markdown code and keep bracketed quote text ([#694](https://github.com/hawk90/revue/issues/694)) ([8645071](https://github.com/hawk90/revue/commit/86450711dbd027afdb999ac1aa5ad7f1280834c0))
* **widget:** ignore infinite values when scaling a Sparkline ([a238a98](https://github.com/hawk90/revue/commit/a238a989b210c06a5139f272c6dd3f1aafc938bb))
* **widget:** Input keeps 100 undo steps and undoes typed-over selections at once ([28a8d20](https://github.com/hawk90/revue/commit/28a8d2096679c7f53c10c91261e55405cee6867d))
* **widget:** keep Chart from panicking on non-finite data and big legends ([a238a98](https://github.com/hawk90/revue/commit/a238a989b210c06a5139f272c6dd3f1aafc938bb))
* **widget:** keep DataGrid row numbers inside their gutter ([a238a98](https://github.com/hawk90/revue/commit/a238a989b210c06a5139f272c6dd3f1aafc938bb))
* **widget:** keep SortableList's drag state consistent after a drop ([d4feac0](https://github.com/hawk90/revue/commit/d4feac0b7e1757b752ffba69f7f7874d639ba369))
* **widget:** keep the selected Table row on screen with overscan ([a238a98](https://github.com/hawk90/revue/commit/a238a989b210c06a5139f272c6dd3f1aafc938bb))
* **widget:** keep Waveline's background and fix area_wave/spectrum ([a238a98](https://github.com/hawk90/revue/commit/a238a989b210c06a5139f272c6dd3f1aafc938bb))
* **widget:** lay border titles out by display width, not bytes or chars ([#684](https://github.com/hawk90/revue/issues/684)) ([d52c764](https://github.com/hawk90/revue/commit/d52c764bd5ddf3c14faa50473b3f189c24ba7518))
* **widget:** let FilePicker::go_up leave the current directory ([28a8d20](https://github.com/hawk90/revue/commit/28a8d2096679c7f53c10c91261e55405cee6867d))
* **widget:** let show() and toggle() reverse a running leave animation ([d4feac0](https://github.com/hawk90/revue/commit/d4feac0b7e1757b752ffba69f7f7874d639ba369))
* **widget:** List scrolls to keep the selected item on screen ([d4feac0](https://github.com/hawk90/revue/commit/d4feac0b7e1757b752ffba69f7f7874d639ba369))
* **widget:** make height()/width() agree with what each widget paints ([#693](https://github.com/hawk90/revue/issues/693)) ([492ff47](https://github.com/hawk90/revue/commit/492ff47b5303e2b8e247ca5a355e955d4298325d))
* **widget:** place an inline-drawn Toast at its ToastPosition ([28a8d20](https://github.com/hawk90/revue/commit/28a8d2096679c7f53c10c91261e55405cee6867d))
* **widget:** place wide-character text by terminal columns ([#690](https://github.com/hawk90/revue/issues/690)) ([ec0aaf6](https://github.com/hawk90/revue/commit/ec0aaf6539b0c185d9f8fda01eb00f9be534edab))
* **widget:** Presentation no longer panics in small areas ([d4feac0](https://github.com/hawk90/revue/commit/d4feac0b7e1757b752ffba69f7f7874d639ba369))
* **widget:** render Markdown tables, bullets, code blocks and paragraphs correctly ([#686](https://github.com/hawk90/revue/issues/686)) ([2006276](https://github.com/hawk90/revue/commit/2006276aa5fc7efedc80a5a38b06d126de84648b))
* **widget:** route container children through render_child so they reach the DOM ([#620](https://github.com/hawk90/revue/issues/620)) ([75a56d6](https://github.com/hawk90/revue/commit/75a56d69425e0357cdb034403df2b5834033b930))
* **widget:** SelectionList draws its bg() color ([28a8d20](https://github.com/hawk90/revue/commit/28a8d2096679c7f53c10c91261e55405cee6867d))
* **widget:** settle the Transition phase when there is nothing to animate ([d4feac0](https://github.com/hawk90/revue/commit/d4feac0b7e1757b752ffba69f7f7874d639ba369))
* **widget:** show Input placeholder while the input is focused ([#685](https://github.com/hawk90/revue/issues/685)) ([ec5bb7e](https://github.com/hawk90/revue/commit/ec5bb7ecb4d839ef8ebbce4384c402e548fb1edd))
* **widget:** start a new RichText row at each newline ([#688](https://github.com/hawk90/revue/issues/688)) ([2321c19](https://github.com/hawk90/revue/commit/2321c195ab9a3b868740685225034c02a18a31b0))
* **widget:** start FilePicker history at the start directory ([28a8d20](https://github.com/hawk90/revue/commit/28a8d2096679c7f53c10c91261e55405cee6867d))
* **widget:** stop chart legends underflowing when larger than the area ([a238a98](https://github.com/hawk90/revue/commit/a238a989b210c06a5139f272c6dd3f1aafc938bb))
* **widget:** stop Diagram panicking when nodes do not fit their cells ([d4feac0](https://github.com/hawk90/revue/commit/d4feac0b7e1757b752ffba69f7f7874d639ba369))
* **widget:** stop MarkdownPresentation panicking in narrow areas ([d4feac0](https://github.com/hawk90/revue/commit/d4feac0b7e1757b752ffba69f7f7874d639ba369))
* **widget:** stop Slider panicking when no room is left for its track ([d4feac0](https://github.com/hawk90/revue/commit/d4feac0b7e1757b752ffba69f7f7874d639ba369))
* **widget:** Tag no longer panics in a zero-width area ([d4feac0](https://github.com/hawk90/revue/commit/d4feac0b7e1757b752ffba69f7f7874d639ba369))


### Performance Improvements

* **app:** skip the layout pass nothing reads ([#674](https://github.com/hawk90/revue/issues/674)) ([4de22ab](https://github.com/hawk90/revue/commit/4de22ab7c221663b59b90041bfcd79291e05fae6))

## [2.75.0](https://github.com/hawk90/revue/compare/v2.74.0...v2.75.0) (2026-08-23)


### Features

* 3.0 리팩터 안전망 (Phase 0) ([#597](https://github.com/hawk90/revue/issues/597)) ([db75692](https://github.com/hawk90/revue/commit/db7569215ffa9e8a18e5093caaccf95cc037a202))
* **dom:** build the DOM from the render traversal (F-4/F-5) ([#602](https://github.com/hawk90/revue/issues/602)) ([b27bd0d](https://github.com/hawk90/revue/commit/b27bd0d6b73fe85ec397960a6e5faff7899f539c))
* keyed reconciliation and per-frame DOM updates (Phase 1) ([#604](https://github.com/hawk90/revue/issues/604)) ([0742ff2](https://github.com/hawk90/revue/commit/0742ff252a116120cd274e529708cd7e355e0307))
* **layout:** let CSS gap reach the containers ([#606](https://github.com/hawk90/revue/issues/606)) ([249d847](https://github.com/hawk90/revue/commit/249d847dc157ce0cf9e332d6d20b3f5566390032)), closes [#599](https://github.com/hawk90/revue/issues/599)


### Bug Fixes

* **ci:** make the MSRV job actually check the MSRV ([#608](https://github.com/hawk90/revue/issues/608)) ([3b29701](https://github.com/hawk90/revue/commit/3b2970179037cd468917326f7216fc364809486c))
* **ci:** test the proc-macro crate when it changes ([#607](https://github.com/hawk90/revue/issues/607)) ([da3eeed](https://github.com/hawk90/revue/commit/da3eeed3f30a735d73f13392eb228435b31738bc))
* **layout:** link the layout tree, and let CSS box properties work ([#605](https://github.com/hawk90/revue/issues/605)) ([6d305e7](https://github.com/hawk90/revue/commit/6d305e7437d34ca3d8ef6bfa967bd8ad7a187e32)), closes [#599](https://github.com/hawk90/revue/issues/599)
* **render:** always repaint from the view ([#601](https://github.com/hawk90/revue/issues/601)) ([d5ec29b](https://github.com/hawk90/revue/commit/d5ec29b0db246102616f2aac46cedc2fc1b61a69))

## [2.74.0](https://github.com/hawk90/revue/compare/v2.73.0...v2.74.0) (2026-07-04)


### Features

* **datagrid:** render frozen columns and horizontal scroll ([#584](https://github.com/hawk90/revue/issues/584)) ([9667413](https://github.com/hawk90/revue/commit/96674138f4d03776b480643d350fa4da2134a570))
* **textarea:** real regex search in find/replace behind `regex` feature ([#587](https://github.com/hawk90/revue/issues/587)) ([9c0c4c1](https://github.com/hawk90/revue/commit/9c0c4c1d8187f32cc2f0ff593d94d8827035c4ac))

## [2.73.0](https://github.com/hawk90/revue/compare/v2.72.0...v2.73.0) (2026-07-04)


### Features

* **textarea:** wire find/replace and multi-cursor key bindings ([#581](https://github.com/hawk90/revue/issues/581)) ([835ddee](https://github.com/hawk90/revue/commit/835ddeeedfdc63e12a0df98eec3b01d3820fe72e))


### Bug Fixes

* **link:** stop accidental browser launches ([#583](https://github.com/hawk90/revue/issues/583)) ([5581c47](https://github.com/hawk90/revue/commit/5581c470966cff2c3d3dae6349f3705cf3eb2bce))

## [2.72.0](https://github.com/hawk90/revue/compare/v2.71.1...v2.72.0) (2026-07-04)


### Features

* **textarea:** implement soft wrap rendering ([#578](https://github.com/hawk90/revue/issues/578)) ([285ea4c](https://github.com/hawk90/revue/commit/285ea4c8f71e13d565ff2706efc0c50b7668fb3c))


### Bug Fixes

* **ci:** repair framework-check.yml + refresh framework comparison ([#575](https://github.com/hawk90/revue/issues/575)) ([5125ef6](https://github.com/hawk90/revue/commit/5125ef67e9fd7ad61450f0d2caef7bc6f70e0d41))

## [2.71.1](https://github.com/hawk90/revue/compare/v2.71.0...v2.71.1) (2026-04-15)


### Bug Fixes

* **widget:** address audit findings from refactoring PRs ([67faad9](https://github.com/hawk90/revue/commit/67faad939e193b874deaff13f32bb3dd206268ba))

## [2.71.0](https://github.com/hawk90/revue/compare/v2.70.0...v2.71.0) (2026-04-05)


### Features

* **layout:** implement flex-wrap in Stack and add Dock tests ([#559](https://github.com/hawk90/revue/issues/559)) ([7b1a914](https://github.com/hawk90/revue/commit/7b1a9146a6d88ba5a7dd64a68d09706d938a1ac9))

## [2.70.0](https://github.com/hawk90/revue/compare/v2.69.0...v2.70.0) (2026-04-04)


### Features

* **view:** add needs_render() for widget-level render skipping ([#553](https://github.com/hawk90/revue/issues/553)) ([cf8d4e2](https://github.com/hawk90/revue/commit/cf8d4e237c52ab0343e2be7fcca6fb96656dfb40))

## [2.69.0](https://github.com/hawk90/revue/compare/v2.68.0...v2.69.0) (2026-04-04)


### Features

* add CSS showcase example, STABILITY.md, fix template macros ([#552](https://github.com/hawk90/revue/issues/552)) ([28270ac](https://github.com/hawk90/revue/commit/28270acccf7102cbc0cb37e21812a963341f89f3))

## [2.68.0](https://github.com/hawk90/revue/compare/v2.67.0...v2.68.0) (2026-04-04)


### Features

* **render:** auto-apply overflow clipping in Stack and Border ([#550](https://github.com/hawk90/revue/issues/550)) ([0ba58df](https://github.com/hawk90/revue/commit/0ba58dfd7d30b62ddf48da4fed8e540b75bd01d2))

## [2.67.0](https://github.com/hawk90/revue/compare/v2.66.1...v2.67.0) (2026-04-04)


### Features

* add 4 starter templates for new projects ([#545](https://github.com/hawk90/revue/issues/545)) ([fb1c4e8](https://github.com/hawk90/revue/commit/fb1c4e8915e9beeee283a1397a3474d7aa54833a))

## [2.66.1](https://github.com/hawk90/revue/compare/v2.66.0...v2.66.1) (2026-04-04)


### Bug Fixes

* resolve broken rustdoc intra-doc link ([#548](https://github.com/hawk90/revue/issues/548)) ([ba3b6cd](https://github.com/hawk90/revue/commit/ba3b6cd402e1a645903be969adf2dd9b188bcde6))

## [2.66.0](https://github.com/hawk90/revue/compare/v2.65.0...v2.66.0) (2026-04-04)


### Features

* **render:** implement overflow clipping in RenderContext ([#546](https://github.com/hawk90/revue/issues/546)) ([4f024c4](https://github.com/hawk90/revue/commit/4f024c4ec3b09b7632d27e403143db7336bd2464))

## [2.65.0](https://github.com/hawk90/revue/compare/v2.64.0...v2.65.0) (2026-04-04)


### Features

* **css:** add overflow property ([#532](https://github.com/hawk90/revue/issues/532)) ([fcb2803](https://github.com/hawk90/revue/commit/fcb2803f1a0a086e273ed77988564a077f75ebc3))

## [2.64.0](https://github.com/hawk90/revue/compare/v2.63.0...v2.64.0) (2026-04-04)


### Features

* **css:** add var() fallback, HSL colors, and 50+ named colors ([#530](https://github.com/hawk90/revue/issues/530)) ([dff18ae](https://github.com/hawk90/revue/commit/dff18aecdc806b606652875472485d3b6611ed2c))

## [2.63.0](https://github.com/hawk90/revue/compare/v2.62.0...v2.63.0) (2026-04-04)


### Features

* **css:** add text-align, font-weight, text-decoration properties ([#529](https://github.com/hawk90/revue/issues/529)) ([c99794e](https://github.com/hawk90/revue/commit/c99794e1e056561a53addf3cb0e49979e623945b))

## [2.62.0](https://github.com/hawk90/revue/compare/v2.61.2...v2.62.0) (2026-04-03)


### Features

* **css:** add border shorthand, flex-wrap, align-self, order, gap ([#531](https://github.com/hawk90/revue/issues/531)) ([8f2eadb](https://github.com/hawk90/revue/commit/8f2eadb8709803b6da0a15d9248e9c04fb204d18))


### Bug Fixes

* replace production unwrap() calls with safe alternatives ([#534](https://github.com/hawk90/revue/issues/534)) ([54d60de](https://github.com/hawk90/revue/commit/54d60de2e37190f09830e5902d8f0132cda4a69d))


### Performance Improvements

* **style:** eliminate Vec clone in selector cache hot path ([#533](https://github.com/hawk90/revue/issues/533)) ([0e8dac8](https://github.com/hawk90/revue/commit/0e8dac8941168732a864bcf4cf6b3368287c7224))

## [2.61.2](https://github.com/hawk90/revue/compare/v2.61.1...v2.61.2) (2026-04-03)


### Performance Improvements

* **render:** replace format!() allocations with write!() in image protocols ([#535](https://github.com/hawk90/revue/issues/535)) ([6cca4de](https://github.com/hawk90/revue/commit/6cca4de43e02aad3a1fd6547b1c1fb30f52ef8ab))

## [2.61.1](https://github.com/hawk90/revue/compare/v2.61.0...v2.61.1) (2026-04-02)


### Bug Fixes

* replace silent error suppression with log warnings ([#525](https://github.com/hawk90/revue/issues/525)) ([a6935e5](https://github.com/hawk90/revue/commit/a6935e5bfa08ce1fbd036c9b9d63ecebc3a9a211))

## [2.61.0](https://github.com/hawk90/revue/compare/v2.60.1...v2.61.0) (2026-04-02)


### Features

* **modal:** integrate FocusTrap for keyboard focus management ([#523](https://github.com/hawk90/revue/issues/523)) ([5e6e895](https://github.com/hawk90/revue/commit/5e6e89539a757b33274ddf9b0383360493c4c6f5))

## [2.60.1](https://github.com/hawk90/revue/compare/v2.60.0...v2.60.1) (2026-04-02)


### Performance Improvements

* **render:** partial buffer updates using dirty regions ([#522](https://github.com/hawk90/revue/issues/522)) ([512e08d](https://github.com/hawk90/revue/commit/512e08da562f71bc43c031794ae9f2bd116d0c99))

## [2.60.0](https://github.com/hawk90/revue/compare/v2.59.4...v2.60.0) (2026-03-31)


### Features

* **css:** support An+B formula in :nth-child() and :nth-last-child() ([#521](https://github.com/hawk90/revue/issues/521)) ([45ddb7e](https://github.com/hawk90/revue/commit/45ddb7e3f3907f2bef02005059b4c122fe918030))

## [2.59.4](https://github.com/hawk90/revue/compare/v2.59.3...v2.59.4) (2026-03-31)


### Bug Fixes

* resolve runtime bugs, unicode rendering, and usability issues across 45 files ([#516](https://github.com/hawk90/revue/issues/516)) ([b8dffe4](https://github.com/hawk90/revue/commit/b8dffe4176704abb8423a6187931b654c9f8dbf7))

## [2.59.3](https://github.com/hawk90/revue/compare/v2.59.2...v2.59.3) (2026-03-23)


### Bug Fixes

* resolve layout bugs, edge cases, and add Stack flex-grow support ([#514](https://github.com/hawk90/revue/issues/514)) ([e9f72fc](https://github.com/hawk90/revue/commit/e9f72fc4a68216ecd9b9e6c53c536692d1a20a37))

## [2.59.2](https://github.com/hawk90/revue/compare/v2.59.1...v2.59.2) (2026-03-20)


### Bug Fixes

* **render:** focus brackets render inside area, add overlap tests ([883a208](https://github.com/hawk90/revue/commit/883a2087817e2155da5105c499d9b62bd2ca58cf))

## [2.59.1](https://github.com/hawk90/revue/compare/v2.59.0...v2.59.1) (2026-03-20)


### Bug Fixes

* **api:** add Combobox get_value getter, clamp Select selected index ([#503](https://github.com/hawk90/revue/issues/503)) ([7510630](https://github.com/hawk90/revue/commit/7510630240d1b24587e6b10ee7cc4f8f5b98790f))
* **ci:** add fetch-depth 2 for paths-filter in CI changes detection ([5b9aa19](https://github.com/hawk90/revue/commit/5b9aa19ca2e2a6f32aca7094c70105e9443a0eb5))
* **input:** skip key events when widget is not focused ([#506](https://github.com/hawk90/revue/issues/506)) ([c4c3dd9](https://github.com/hawk90/revue/commit/c4c3dd97515b46e7a8645dff6a7878253e6eb6e1))
* **ux:** auto-close dropdown on focus loss, improve Tab handling ([#507](https://github.com/hawk90/revue/issues/507)) ([a77aeb8](https://github.com/hawk90/revue/commit/a77aeb87bbdfb0b7be5f270e6ec181f5230695a4))
* **ux:** improve TextArea defaults with editor preset and wrap-by-default ([#504](https://github.com/hawk90/revue/issues/504)) ([e2b34c1](https://github.com/hawk90/revue/commit/e2b34c1d92374e97c40b5629a29d9b12655f7a44))

## [2.59.0](https://github.com/hawk90/revue/compare/v2.58.12...v2.59.0) (2026-03-20)


### Features

* **render:** add overlay rendering system for floating UI elements ([#501](https://github.com/hawk90/revue/issues/501)) ([9c8e553](https://github.com/hawk90/revue/commit/9c8e55392f22ff87586af1a84bb4e7f9a080c278))


### Bug Fixes

* **render:** use resolved colors instead of hardcoded white for theme adaptability ([#499](https://github.com/hawk90/revue/issues/499)) ([ac02327](https://github.com/hawk90/revue/commit/ac023275b0c175f866dc52b4e405ee626c94ef9b))
* **security,perf:** clipboard ANSI injection, terminal bounds, O(n²) fuzzy match ([#502](https://github.com/hawk90/revue/issues/502)) ([45d2f5a](https://github.com/hawk90/revue/commit/45d2f5a716c6989f12723faab0e20ee0be2e7246))

## [2.58.12](https://github.com/hawk90/revue/compare/v2.58.11...v2.58.12) (2026-03-19)


### Bug Fixes

* **render:** card shadow bounds, terminal indicator underflow, form border guard ([#495](https://github.com/hawk90/revue/issues/495)) ([1c7a996](https://github.com/hawk90/revue/commit/1c7a9968914c99a3355ad287895b856a2951b6a3))
* **ux:** add modal button focus indicator and select empty state message ([#494](https://github.com/hawk90/revue/issues/494)) ([52b4c84](https://github.com/hawk90/revue/commit/52b4c8493d090f38ac35f508e612cdd516213a44))

## [2.58.11](https://github.com/hawk90/revue/compare/v2.58.10...v2.58.11) (2026-03-19)


### Bug Fixes

* **ci:** add bootstrap-sha to release-please config ([34b033e](https://github.com/hawk90/revue/commit/34b033e6a900b9152b4cd6c730335e3d66497566))

## [2.58.10](https://github.com/hawk90/revue/compare/v2.58.9...v2.58.10) (2026-03-19)


### Bug Fixes

* **render:** runtime bugs and deduplicate char_width rendering loops ([#484](https://github.com/hawk90/revue/issues/484)) ([ee02d6b](https://github.com/hawk90/revue/commit/ee02d6b206db66689f6104aca83cf21c9acb48ed))

## [2.58.9](https://github.com/hawk90/revue/compare/v2.58.8...v2.58.9) (2026-03-18)


### Bug Fixes

* **render:** wide char rendering in developer and utility widgets ([#482](https://github.com/hawk90/revue/issues/482)) ([102947c](https://github.com/hawk90/revue/commit/102947c2186cf21b4f4e909914d82144f8d54d79))

## [2.58.8](https://github.com/hawk90/revue/compare/v2.58.7...v2.58.8) (2026-03-18)


### Bug Fixes

* **render:** wide char rendering in alert, tabs, breadcrumb, badge, accordion, status ([#481](https://github.com/hawk90/revue/issues/481)) ([639bfad](https://github.com/hawk90/revue/commit/639bfad453fddedcb311d179de045129687c892e))

## [2.58.7](https://github.com/hawk90/revue/compare/v2.58.6...v2.58.7) (2026-03-18)


### Bug Fixes

* **render:** sparkline bounds width, datagrid row numbers, tree indent ([#479](https://github.com/hawk90/revue/issues/479)) ([cdca2fd](https://github.com/hawk90/revue/commit/cdca2fd5e0c7a177bef6e62dcc5401adf9877641))

## [2.58.6](https://github.com/hawk90/revue/compare/v2.58.5...v2.58.6) (2026-03-18)


### Bug Fixes

* **render:** tooltip arrow overlap, input CJK clipping, modal content layout ([#477](https://github.com/hawk90/revue/issues/477)) ([233b4b7](https://github.com/hawk90/revue/commit/233b4b771e17909c1a37c698e483d07544b87f4b))

## [2.58.5](https://github.com/hawk90/revue/compare/v2.58.4...v2.58.5) (2026-03-18)


### Bug Fixes

* **render:** barchart negative values, heatmap contrast, checkbox disabled state ([#475](https://github.com/hawk90/revue/issues/475)) ([1bc0170](https://github.com/hawk90/revue/commit/1bc0170d8a9ad90ca49d7e742277216d6a6b85f0))

## [2.58.4](https://github.com/hawk90/revue/compare/v2.58.3...v2.58.4) (2026-03-18)


### Bug Fixes

* **render:** switch emoji width, modal border guard, popover shadow bounds ([#473](https://github.com/hawk90/revue/issues/473)) ([acd44d4](https://github.com/hawk90/revue/commit/acd44d4ba89a61d15b06d6c1c1dbe3ee0fb4b876))

## [2.58.3](https://github.com/hawk90/revue/compare/v2.58.2...v2.58.3) (2026-03-18)


### Bug Fixes

* **textarea:** use char indices instead of byte indices for cursor ([#471](https://github.com/hawk90/revue/issues/471)) ([5f3806f](https://github.com/hawk90/revue/commit/5f3806f8ab7ba5380573aa0958a7e17cdd94db55))

## [2.58.2](https://github.com/hawk90/revue/compare/v2.58.1...v2.58.2) (2026-03-18)


### Bug Fixes

* **render:** use unicode display width for CJK/emoji in widgets ([#469](https://github.com/hawk90/revue/issues/469)) ([22fc9ef](https://github.com/hawk90/revue/commit/22fc9ef2c6e657587abaf3c3f39246f7248fd549))

## [2.58.1](https://github.com/hawk90/revue/compare/v2.58.0...v2.58.1) (2026-03-02)


### Bug Fixes

* **render:** color_picker double-offset and test coverage gaps ([#464](https://github.com/hawk90/revue/issues/464)) ([45430ef](https://github.com/hawk90/revue/commit/45430efd366cff12e00d736b9b00a939dad01efc))

## [2.58.0](https://github.com/hawk90/revue/compare/v2.57.0...v2.58.0) (2026-03-01)


### Features

* **render:** switch all draw_* methods to relative coordinates ([#462](https://github.com/hawk90/revue/issues/462)) ([f2711ba](https://github.com/hawk90/revue/commit/f2711ba4d4cc3a44edfe6a1481b153e6b372b7e3))

## [2.57.0](https://github.com/hawk90/revue/compare/v2.56.0...v2.57.0) (2026-03-01)


### Features

* relative coordinates API + showcase per-example navigation ([#460](https://github.com/hawk90/revue/issues/460)) ([fe4b869](https://github.com/hawk90/revue/commit/fe4b869d5f835bd630dd850c604c74df12eab0e4))

## [2.56.0](https://github.com/hawk90/revue/compare/v2.55.0...v2.56.0) (2026-03-01)


### Features

* **showcase:** add size constraint demonstrations to layout tabs ([#458](https://github.com/hawk90/revue/issues/458)) ([c01bfb7](https://github.com/hawk90/revue/commit/c01bfb74816633d1b517a51a22fdc972ea045ede))

## [2.55.0](https://github.com/hawk90/revue/compare/v2.54.0...v2.55.0) (2026-03-01)


### Features

* **layout:** add min/max size constraints to remaining layout widgets ([#456](https://github.com/hawk90/revue/issues/456)) ([fec03c8](https://github.com/hawk90/revue/commit/fec03c818842de39360b7d730f93eed11014f67d))

## [2.54.0](https://github.com/hawk90/revue/compare/v2.53.0...v2.54.0) (2026-02-28)


### Features

* add Interactive trait, focus indicators, and gauge background colors ([#454](https://github.com/hawk90/revue/issues/454)) ([06929ab](https://github.com/hawk90/revue/commit/06929ab7d779cad142a6d13157dd90cc6194f9ab))

## [2.53.0](https://github.com/hawk90/revue/compare/v2.52.2...v2.53.0) (2026-02-20)


### Features

* add Interactive trait and focus indicators to Switch, Link, Select ([#452](https://github.com/hawk90/revue/issues/452)) ([c671115](https://github.com/hawk90/revue/commit/c671115fe73bcdb9b55a39c52b01052af6ea3e72))

## [2.52.2](https://github.com/hawk90/revue/compare/v2.52.1...v2.52.2) (2026-02-20)


### Bug Fixes

* complete RichTextEditor formatting display and undo/redo ([#450](https://github.com/hawk90/revue/issues/450)) ([8b6c9ba](https://github.com/hawk90/revue/commit/8b6c9bac5a6527781ad04cec1670facf73a88e34))

## [2.52.1](https://github.com/hawk90/revue/compare/v2.52.0...v2.52.1) (2026-02-20)


### Bug Fixes

* wire up unimplemented UI/UX features and fix dead code ([#448](https://github.com/hawk90/revue/issues/448)) ([cb8798a](https://github.com/hawk90/revue/commit/cb8798aab5e951191e91000d97a043681b21ca49))

## [2.52.0](https://github.com/hawk90/revue/compare/v2.51.0...v2.52.0) (2026-02-20)


### Features

* add z-index, error boundary, form errors, tree enhancements, undo stack, multi-sort, focus indicators, container queries, and calc() ([#446](https://github.com/hawk90/revue/issues/446)) ([98ee910](https://github.com/hawk90/revue/commit/98ee910d93d05842b4b889b11143badfb28edf01))

## [2.51.0](https://github.com/hawk90/revue/compare/v2.50.0...v2.51.0) (2026-02-20)


### Features

* add showcase demo app with 25+ widgets across 4 tabs ([#444](https://github.com/hawk90/revue/issues/444)) ([039cc4e](https://github.com/hawk90/revue/commit/039cc4ec4b76556f14d9e321a2fca962fc71f8c5))

## [2.50.0](https://github.com/hawk90/revue/compare/v2.49.0...v2.50.0) (2026-02-18)


### Features

* **app:** add declarative router with reactive state and Link widget ([#436](https://github.com/hawk90/revue/issues/436)) ([7a04e3e](https://github.com/hawk90/revue/commit/7a04e3e464b680cf7658cf3aad915181737e3fdc))

## [2.49.0](https://github.com/hawk90/revue/compare/v2.48.0...v2.49.0) (2026-02-18)


### Features

* **widget:** add virtual scrolling to Table widget ([#434](https://github.com/hawk90/revue/issues/434)) ([f1e256a](https://github.com/hawk90/revue/commit/f1e256a35dd442c4c0cadd821c03c257df121bd4))

## [2.48.0](https://github.com/hawk90/revue/compare/v2.47.0...v2.48.0) (2026-02-18)


### Features

* **style:** add CSS [@keyframes](https://github.com/keyframes) and animation property parsing ([#432](https://github.com/hawk90/revue/issues/432)) ([233cbf1](https://github.com/hawk90/revue/commit/233cbf131415e4317fd86bb6a771225a8083fbc4))

## [2.47.0](https://github.com/hawk90/revue/compare/v2.46.10...v2.47.0) (2026-02-17)


### Features

* **widget:** add animated GradientBox widget ([#430](https://github.com/hawk90/revue/issues/430)) ([c8fd7b3](https://github.com/hawk90/revue/commit/c8fd7b3de2ee63ddca3f6c674991d47e44ce4d28))

## [2.46.10](https://github.com/hawk90/revue/compare/v2.46.9...v2.46.10) (2026-02-17)


### Bug Fixes

* **ci:** run tests for coverage instead of lib-only ([abaeccc](https://github.com/hawk90/revue/commit/abaeccc23004061f287a939ab0359cabab1099a6))

## [2.46.9](https://github.com/hawk90/revue/compare/v2.46.8...v2.46.9) (2026-02-17)


### Bug Fixes

* **image:** add limits to prevent DoS ([7bf9bb1](https://github.com/hawk90/revue/commit/7bf9bb139c89433c1b548d8b192c741ba00f4a36))

## [2.46.8](https://github.com/hawk90/revue/compare/v2.46.7...v2.46.8) (2026-02-17)


### Bug Fixes

* **httpclient:** add URL validation and encoding ([8abf051](https://github.com/hawk90/revue/commit/8abf051204a76dd47c97d0f228fed7646335595c))

## [2.46.7](https://github.com/hawk90/revue/compare/v2.46.6...v2.46.7) (2026-02-17)


### Bug Fixes

* add limits to JSON, CSV, diff, and CSS parsers ([03512a1](https://github.com/hawk90/revue/commit/03512a18c8c494cb29366c081398a26ff5cf42a1))

## [2.46.6](https://github.com/hawk90/revue/compare/v2.46.5...v2.46.6) (2026-02-17)


### Bug Fixes

* harden undo/redo and layout against abuse ([ca97fa3](https://github.com/hawk90/revue/commit/ca97fa3d06f8095aa3ad0ed886a8442103420937))

## [2.46.5](https://github.com/hawk90/revue/compare/v2.46.4...v2.46.5) (2026-02-17)


### Bug Fixes

* add DoS protection for paste events and task queues ([f4778d0](https://github.com/hawk90/revue/commit/f4778d0d95ca2eafa6426b66e32742930bc58440))

## [2.46.4](https://github.com/hawk90/revue/compare/v2.46.3...v2.46.4) (2026-02-17)


### Bug Fixes

* harden clipboard operations against abuse ([292da84](https://github.com/hawk90/revue/commit/292da8435a4303dc87a94c2e3d6304184387b588))

## [2.46.3](https://github.com/hawk90/revue/compare/v2.46.2...v2.46.3) (2026-02-17)


### Bug Fixes

* **security:** improve error handling and performance ([#421](https://github.com/hawk90/revue/issues/421)) ([d4d279a](https://github.com/hawk90/revue/commit/d4d279a24b833b71825a032cb4a5e431ff489702))

## [2.46.2](https://github.com/hawk90/revue/compare/v2.46.1...v2.46.2) (2026-02-17)


### Bug Fixes

* include CSS themes in package ([7fc1155](https://github.com/hawk90/revue/commit/7fc1155ae124b16a30f1de69c85bd04868ed1150))

## [2.46.1](https://github.com/hawk90/revue/compare/v2.46.0...v2.46.1) (2026-02-17)


### Bug Fixes

* resolve critical security issues ([#417](https://github.com/hawk90/revue/issues/417)) ([9472502](https://github.com/hawk90/revue/commit/9472502ade15f1c910d2e349e07c49f9354ce248))

## [2.46.0](https://github.com/hawk90/revue/compare/v2.45.4...v2.46.0) (2026-02-16)


### Features

* extract tests from source files to separate test files ([#414](https://github.com/hawk90/revue/issues/414)) ([54db695](https://github.com/hawk90/revue/commit/54db695c1d3b9e161164966243597540ec7fc591))

## [2.45.4](https://github.com/hawk90/revue/compare/v2.45.3...v2.45.4) (2026-02-04)


### Bug Fixes

* phase 4 additional security hardening ([#404](https://github.com/hawk90/revue/issues/404)) ([1e28801](https://github.com/hawk90/revue/commit/1e2880135f0350ee9a270aa0629397ff12f7c258))

## [2.45.3](https://github.com/hawk90/revue/compare/v2.45.2...v2.45.3) (2026-02-03)


### Performance Improvements

* phase 2 high-ROI performance optimizations ([#397](https://github.com/hawk90/revue/issues/397)) ([5621939](https://github.com/hawk90/revue/commit/56219391328968e35014f091b5d3dbfc9c949ab9))

## [2.45.2](https://github.com/hawk90/revue/compare/v2.45.1...v2.45.2) (2026-02-03)


### Bug Fixes

* phase 1 critical security hardening ([#395](https://github.com/hawk90/revue/issues/395)) ([4e7a88d](https://github.com/hawk90/revue/commit/4e7a88d497376c5006854b528049beb0431a8c4f))

## [2.45.1](https://github.com/hawk90/revue/compare/v2.45.0...v2.45.1) (2026-02-03)


### Bug Fixes

* **ci:** allow 'consts' identifier in typos configuration ([a59c9d7](https://github.com/hawk90/revue/commit/a59c9d7d226d8cc0f18a03782d842bb50929704f))


### Performance Improvements

* **layout:** optimize grid layout to reduce cloning ([#391](https://github.com/hawk90/revue/issues/391)) ([8d0259c](https://github.com/hawk90/revue/commit/8d0259c4696f9b20340dfeb38f850d8416724bf8))

## [2.45.0](https://github.com/hawk90/revue/compare/v2.44.13...v2.45.0) (2026-02-02)


### Features

* **bench:** add widget, patterns, and utils benchmarks ([#388](https://github.com/hawk90/revue/issues/388)) ([04d9a6b](https://github.com/hawk90/revue/commit/04d9a6bb40391deb83706d524595233b030cc34b))

## [2.44.13](https://github.com/hawk90/revue/compare/v2.44.12...v2.44.13) (2026-02-01)


### Bug Fixes

* **security:** harden against path traversal, buffer overflow, and DoS ([#380](https://github.com/hawk90/revue/issues/380)) ([f6b0b1e](https://github.com/hawk90/revue/commit/f6b0b1efd2e49f89d340536a189c9b95de6a01fa))

## [2.44.12](https://github.com/hawk90/revue/compare/v2.44.11...v2.44.12) (2026-02-01)


### Bug Fixes

* **form:** improve email validation with better format checking ([#378](https://github.com/hawk90/revue/issues/378)) ([f6bc9b7](https://github.com/hawk90/revue/commit/f6bc9b7492e99456dce026e8dbb1fa8157e28068))

## [2.44.11](https://github.com/hawk90/revue/compare/v2.44.10...v2.44.11) (2026-02-01)


### Performance Improvements

* code quality and performance optimizations ([#376](https://github.com/hawk90/revue/issues/376)) ([531fe68](https://github.com/hawk90/revue/commit/531fe688f0233c1db09f1d0b4d05cbadc1081d18))

## [2.44.10](https://github.com/hawk90/revue/compare/v2.44.9...v2.44.10) (2026-02-01)


### Bug Fixes

* **security:** comprehensive security and bug fixes ([#374](https://github.com/hawk90/revue/issues/374)) ([db2aed4](https://github.com/hawk90/revue/commit/db2aed4d769a0716109529f7cd7aaa952eed6c68))

## [2.44.9](https://github.com/hawk90/revue/compare/v2.44.8...v2.44.9) (2026-02-01)


### Bug Fixes

* **security:** fix critical security vulnerabilities in path validation ([#372](https://github.com/hawk90/revue/issues/372)) ([6d707b0](https://github.com/hawk90/revue/commit/6d707b06b8fc91268623406c0c05d0408b0cc109))

## [2.44.8](https://github.com/hawk90/revue/compare/v2.44.7...v2.44.8) (2026-01-31)


### Bug Fixes

* **security:** address remaining path validation edge cases ([#368](https://github.com/hawk90/revue/issues/368)) ([b2395c3](https://github.com/hawk90/revue/commit/b2395c344c4e70fdd203cff1c08d0a751dfc0871))

## [2.44.7](https://github.com/hawk90/revue/compare/v2.44.6...v2.44.7) (2026-01-31)


### Bug Fixes

* **security:** validate non-existent paths in validate_within_base ([51f35b5](https://github.com/hawk90/revue/commit/51f35b5f99a432aff70daa33a6e6c47766efd8c6))

## [2.44.6](https://github.com/hawk90/revue/compare/v2.44.5...v2.44.6) (2026-01-31)


### Bug Fixes

* **hot-reload:** use ref binding in match to avoid move error ([#365](https://github.com/hawk90/revue/issues/365)) ([54b6eea](https://github.com/hawk90/revue/commit/54b6eeacb7735228f4bc6eb00eaa2ea1a4c13bf0))
* **security:** improve path validation security ([#364](https://github.com/hawk90/revue/issues/364)) ([9f764fd](https://github.com/hawk90/revue/commit/9f764fdce4c8853e999b1cbd16beed2a51c4d799))

## [2.44.5](https://github.com/hawk90/revue/compare/v2.44.4...v2.44.5) (2026-01-31)


### Performance Improvements

* **query:** reduce redundant to_lowercase() calls in search ([#360](https://github.com/hawk90/revue/issues/360)) ([1991a1b](https://github.com/hawk90/revue/commit/1991a1ba753c1a419f34b915698fd8691fe01ba2))

## [2.44.4](https://github.com/hawk90/revue/compare/v2.44.3...v2.44.4) (2026-01-31)


### Performance Improvements

* **utils:** optimize Cow&lt;str&gt; to String conversion with into_owned() ([#358](https://github.com/hawk90/revue/issues/358)) ([0f6713a](https://github.com/hawk90/revue/commit/0f6713a88cb34f9f6c71566cacb70298829e0876))

## [2.44.3](https://github.com/hawk90/revue/compare/v2.44.2...v2.44.3) (2026-01-31)


### Bug Fixes

* **utils:** improve edge case handling in path and browser utilities ([#356](https://github.com/hawk90/revue/issues/356)) ([34b3e89](https://github.com/hawk90/revue/commit/34b3e89f3fe1a42ee364c16bdbc83a41fe21fa8f))

## [2.44.2](https://github.com/hawk90/revue/compare/v2.44.1...v2.44.2) (2026-01-31)


### Performance Improvements

* **perf:** 6 critical performance and safety improvements ([0039909](https://github.com/hawk90/revue/commit/0039909a726794a4932974cddc6531064149b573))
* **perf:** 6 critical performance and safety improvements ([#354](https://github.com/hawk90/revue/issues/354)) ([c387508](https://github.com/hawk90/revue/commit/c3875082074218e0a36d5e68edbee8b022e0ebe0))

## [2.44.1](https://github.com/hawk90/revue/compare/v2.44.0...v2.44.1) (2026-01-31)


### Bug Fixes

* **security,perf:** harden path validation, optimize queries, and fix edge cases ([#351](https://github.com/hawk90/revue/issues/351)) ([a3ff8db](https://github.com/hawk90/revue/commit/a3ff8db09fcb70340cfec33f4a65db0c1b97b79a))

## [2.44.0](https://github.com/hawk90/revue/compare/v2.43.4...v2.44.0) (2026-01-31)


### Features

* **utils:** add Once utility for one-shot execution ([#350](https://github.com/hawk90/revue/issues/350)) ([1629307](https://github.com/hawk90/revue/commit/16293071ae0faaf6b71346cf8ec1c1d083618d74))

## [2.43.4](https://github.com/hawk90/revue/compare/v2.43.3...v2.43.4) (2026-01-31)


### Bug Fixes

* **text:** remove non-existent strikethrough from test ([168eb21](https://github.com/hawk90/revue/commit/168eb2191c2cfcb569ed5dc056442637b8aa8baf))

## [2.43.3](https://github.com/hawk90/revue/compare/v2.43.2...v2.43.3) (2026-01-31)


### Performance Improvements

* **css:** add selector indexing to reduce O(n²) complexity ([#345](https://github.com/hawk90/revue/issues/345)) ([8b756c5](https://github.com/hawk90/revue/commit/8b756c56c043973cd841f7d1661dfb3065c8055d))
* **reactive:** avoid Arc clones in notify_subscribers ([#344](https://github.com/hawk90/revue/issues/344)) ([65485f2](https://github.com/hawk90/revue/commit/65485f261357fa00a4f6d434de22a2b47fe810f9))

## [2.43.2](https://github.com/hawk90/revue/compare/v2.43.1...v2.43.2) (2026-01-31)


### Performance Improvements

* **text:** remove per-character allocation in justified text ([#342](https://github.com/hawk90/revue/issues/342)) ([fca7f6d](https://github.com/hawk90/revue/commit/fca7f6db0b97e3f75949fa485b7a11999eb9cd74))

## [2.43.1](https://github.com/hawk90/revue/compare/v2.43.0...v2.43.1) (2026-01-31)


### Bug Fixes

* **security:** fix command injection in accessibility backends ([#340](https://github.com/hawk90/revue/issues/340)) ([4003704](https://github.com/hawk90/revue/commit/40037047400b44224ee131665c404ac4876b448f))

## [2.43.0](https://github.com/hawk90/revue/compare/v2.42.4...v2.43.0) (2026-01-31)


### Features

* **security:** harden FilePicker security validation ([#337](https://github.com/hawk90/revue/issues/337)) ([e53e210](https://github.com/hawk90/revue/commit/e53e210628c71d71a31e259cdac20183399a27b1))

## [2.42.4](https://github.com/hawk90/revue/compare/v2.42.3...v2.42.4) (2026-01-30)


### Bug Fixes

* **security:** add path traversal validation to FilePicker ([#333](https://github.com/hawk90/revue/issues/333)) ([e9efa31](https://github.com/hawk90/revue/commit/e9efa31518e3c3bec00781dae621c3807eb50dff))

## [2.42.3](https://github.com/hawk90/revue/compare/v2.42.2...v2.42.3) (2026-01-30)


### Bug Fixes

* **tests:** add missing filepicker module to widget tests ([57263f0](https://github.com/hawk90/revue/commit/57263f05e17a0e0e520c79d275bac11248fa780c))
* **tests:** prefix unused variables with underscore in filepicker tests ([fade4dc](https://github.com/hawk90/revue/commit/fade4dc8b73d6f139413d0e6c507637c68a4ab62))

## [2.42.2](https://github.com/hawk90/revue/compare/v2.42.1...v2.42.2) (2026-01-30)


### Bug Fixes

* **security:** add URL validation to prevent command injection ([#331](https://github.com/hawk90/revue/issues/331)) ([d0828e1](https://github.com/hawk90/revue/commit/d0828e1d887b640c3285672d52746d0dc1ba919c))

## [2.42.1](https://github.com/hawk90/revue/compare/v2.42.0...v2.42.1) (2026-01-30)


### Bug Fixes

* **test:** update Image widget tests to use correct API ([#329](https://github.com/hawk90/revue/issues/329)) ([919779b](https://github.com/hawk90/revue/commit/919779b9dc6c789aa7beea62f58e2d13efec8ea1))

## [2.42.0](https://github.com/hawk90/revue/compare/v2.41.2...v2.42.0) (2026-01-30)


### Features

* add comprehensive unit tests for canvas braille modules ([#326](https://github.com/hawk90/revue/issues/326)) ([445b524](https://github.com/hawk90/revue/commit/445b5244199c9934899d01630b1e5a23acef1f72))

## [2.41.2](https://github.com/hawk90/revue/compare/v2.41.1...v2.41.2) (2026-01-27)


### Bug Fixes

* replace deprecated global devtools functions with App methods in tests ([#324](https://github.com/hawk90/revue/issues/324)) ([47196f8](https://github.com/hawk90/revue/commit/47196f88d6898504fe84b60718f2428d98c7dc2a))

## [2.41.1](https://github.com/hawk90/revue/compare/v2.41.0...v2.41.1) (2026-01-27)


### Performance Improvements

* optimize critical performance bottlenecks and complete SignalVec implementation ([#322](https://github.com/hawk90/revue/issues/322)) ([f37c5b2](https://github.com/hawk90/revue/commit/f37c5b2e83a2b407bebe5c5148b1859fb5a1b657))

## [2.41.0](https://github.com/hawk90/revue/compare/v2.40.1...v2.41.0) (2026-01-26)


### Features

* **layout:** implement dirty-flag incremental layout optimization ([#319](https://github.com/hawk90/revue/issues/319)) ([fc89e65](https://github.com/hawk90/revue/commit/fc89e6554b6320645449ffa5c246783dad469407))
* **style:** add CSS size limits and layout performance docs ([#317](https://github.com/hawk90/revue/issues/317)) ([0b155ff](https://github.com/hawk90/revue/commit/0b155ff699b4dab3eb4024774b324af402f52927))

## [2.40.1](https://github.com/hawk90/revue/compare/v2.40.0...v2.40.1) (2026-01-26)


### Bug Fixes

* **docs,tests:** correct MSRV badge and fix worker test hang ([51538a0](https://github.com/hawk90/revue/commit/51538a0683dde779f2a543d567eeca6e8d0db621))
* **docs:** change dock.rs code block from ignore to text ([1119922](https://github.com/hawk90/revue/commit/11199222e47e173ea157365e8f384e38f865d8d3))

## [2.40.0](https://github.com/hawk90/revue/compare/v2.39.1...v2.40.0) (2026-01-26)


### Features

* **reactive:** add incremental computed for SignalVec ([3268f56](https://github.com/hawk90/revue/commit/3268f564b1babbdb188da0d2818196dfb67405ec))

## [2.39.1](https://github.com/hawk90/revue/compare/v2.39.0...v2.39.1) (2026-01-26)


### Bug Fixes

* **core:** address critical bugs and add fine-grained reactivity ([#313](https://github.com/hawk90/revue/issues/313)) ([b386919](https://github.com/hawk90/revue/commit/b3869197bb5bc76350185bd860d1bab5d4974ce9))
* **core:** address critical bugs and performance issues ([#311](https://github.com/hawk90/revue/issues/311)) ([f9e9d00](https://github.com/hawk90/revue/commit/f9e9d00cc7cf9a9e4c39c9a17008b12d38dd7df7))

## [2.39.0](https://github.com/hawk90/revue/compare/v2.38.3...v2.39.0) (2026-01-26)


### Features

* **layout:** add dock manager for IDE-style layouts ([#309](https://github.com/hawk90/revue/issues/309)) ([0695eac](https://github.com/hawk90/revue/commit/0695eacdbdd51c6b7f4aa1e828f03ec0274b7483)), closes [#193](https://github.com/hawk90/revue/issues/193)

## [2.38.3](https://github.com/hawk90/revue/compare/v2.38.2...v2.38.3) (2026-01-26)


### Bug Fixes

* **image:** add proper error handling for PNG encoding ([#307](https://github.com/hawk90/revue/issues/307)) ([fbd863a](https://github.com/hawk90/revue/commit/fbd863a7c6676ff21637c67ce8c7c363b36a2b07)), closes [#288](https://github.com/hawk90/revue/issues/288)

## [2.38.2](https://github.com/hawk90/revue/compare/v2.38.1...v2.38.2) (2026-01-26)


### Bug Fixes

* improve code quality and error handling ([#305](https://github.com/hawk90/revue/issues/305)) ([0644a30](https://github.com/hawk90/revue/commit/0644a306749d01c8828b58eec913fe0ea4d5d8b8))

## [2.38.1](https://github.com/hawk90/revue/compare/v2.38.0...v2.38.1) (2026-01-26)


### Bug Fixes

* remove invalid output mapping in release-please workflow ([12eaf8a](https://github.com/hawk90/revue/commit/12eaf8a83655a8266b052e9909498d16508f6a6b))

## [2.38.0](https://github.com/hawk90/revue/compare/v2.37.3...v2.38.0) (2026-01-26)


### Features

* add manual publish workflow as fallback for crates.io ([3eba009](https://github.com/hawk90/revue/commit/3eba00962cef44ccb2d4a096caca1d016cdca0d3))

## [2.37.4](https://github.com/hawk90/revue/compare/v2.37.3...v2.37.4) (2026-01-25)

### Bug Fixes

* **ci:** add revue-macros to release-please extra-files ([694dd3d](https://github.com/hawk90/revue/commit/694dd3d))
* **ci:** fix release logic - prioritize crates.io over changelog ([694dd3d](https://github.comhawk90/revue/commit/694dd3d))

### Miscellaneous

* **ci:** add workflow_dispatch to release-please ([5fcbdbb](https://github.com/hawk90/revue/commit/5fcbdbb))
* **ci:** simplify publish workflow to use only Trusted Publishing ([c1352f8](https://github.com/hawk90/revue/commit/c1352f8))
* **ci:** enable revue-macros publishing and add version to dependency ([8f40cf6](https://github.com/hawk90/revue/commit/8f40cf6))

## [2.37.3](https://github.com/hawk90/revue/compare/v2.37.2...v2.37.3) (2026-01-25)


### Bug Fixes

* enable revue-macros publishing and add version to dependency ([8f40cf6](https://github.com/hawk90/revue/commit/8f40cf6ed67d01ea08a08b58d17789aaa88ea389))

## [2.37.2](https://github.com/hawk90/revue/compare/v2.37.1...v2.37.2) (2026-01-25)


### Bug Fixes

* add workspace configuration for revue-macros ([#300](https://github.com/hawk90/revue/issues/300)) ([3ee4301](https://github.com/hawk90/revue/commit/3ee4301ed1b47b814b1660d85ff41a985eccb904))
* **test:** update grid template test expectations ([769f086](https://github.com/hawk90/revue/commit/769f0862b833463e59c3bed1279dfacdef21df39))

## [2.37.1](https://github.com/hawk90/revue/compare/v2.37.0...v2.37.1) (2026-01-25)


### Bug Fixes

* **macosros:** add publish=false and sync version ([#298](https://github.com/hawk90/revue/issues/298)) ([f6f91f3](https://github.com/hawk90/revue/commit/f6f91f3721f897a462380ad2f50b973565cc6c05))

## [2.37.0](https://github.com/hawk90/revue/compare/v2.36.2...v2.37.0) (2026-01-25)


### Features

* **reactive:** implement Pinia-style store system with derive macro ([#296](https://github.com/hawk90/revue/issues/296)) ([652dbb9](https://github.com/hawk90/revue/commit/652dbb9b29a8ed5715c8fe632be25d46d5651828))

## [2.36.2](https://github.com/hawk90/revue/compare/v2.36.1...v2.36.2) (2026-01-25)


### Bug Fixes

* **safety,image,a11y,publish:** safety improvements and publishing fixes ([#294](https://github.com/hawk90/revue/issues/294)) ([0c9db78](https://github.com/hawk90/revue/commit/0c9db7869ca928fdc87e181b6a06ad05edc31ea6))

## [2.36.1](https://github.com/hawk90/revue/compare/v2.36.0...v2.36.1) (2026-01-25)


### Bug Fixes

* **safety,text:** unwrap removal, text width, and worker improvements ([#290](https://github.com/hawk90/revue/issues/290)) ([13e22e1](https://github.com/hawk90/revue/commit/13e22e1ad3bed2cf0174154309d8ab2ece38e5fd))

## [2.36.0](https://github.com/hawk90/revue/compare/v2.35.0...v2.36.0) (2026-01-25)


### Features

* **event:** add double-click and triple-click detection ([b0a5ee7](https://github.com/hawk90/revue/commit/b0a5ee7419dd9563b3eadcb006b0d3484fc9b2b3)), closes [#167](https://github.com/hawk90/revue/issues/167)

## [2.35.0](https://github.com/hawk90/revue/compare/v2.34.1...v2.35.0) (2026-01-25)


### Features

* **css:** implement padding/margin shorthand parsing ([50aef3a](https://github.com/hawk90/revue/commit/50aef3a371f34c06704dd371219a1107c5d83ebc)), closes [#180](https://github.com/hawk90/revue/issues/180)

## [2.34.1](https://github.com/hawk90/revue/compare/v2.34.0...v2.34.1) (2026-01-24)


### Performance Improvements

* add benchmark suite for reactive updates ([#276](https://github.com/hawk90/revue/issues/276)) ([9c58314](https://github.com/hawk90/revue/commit/9c58314b5bf43753826eef9f58d6beb0cfe50305)), closes [#255](https://github.com/hawk90/revue/issues/255)

## [2.34.0](https://github.com/hawk90/revue/compare/v2.33.4...v2.34.0) (2026-01-24)


### Features

* **tests:** add property-based tests with proptest ([#274](https://github.com/hawk90/revue/issues/274)) ([8e75b08](https://github.com/hawk90/revue/commit/8e75b084ea1025a920f2591fe1c7843df724cd67))

## [Unreleased]

### Changed
- Development builds now use `2.33.4-SHA` format for precise version tracking

### Refactoring
- **widgets:** split large widget files into focused submodules
- **markdown:** improve blockquote and admonition handling
- **textarea:** add default selection background color
- **tests:** add feature guards, fix slow worker pool test

## [2.33.4](https://github.com/hawk90/revue/compare/v2.33.3...v2.33.4) (2026-01-22)


### Performance Improvements

* **dom:** use Vec::with_capacity in StyleResolver::match_node ([#266](https://github.com/hawk90/revue/issues/266)) ([b798ecf](https://github.com/hawk90/revue/commit/b798ecffaf84980e0f1f70669d533a94179d614a))

## [2.33.3](https://github.com/hawk90/revue/compare/v2.33.2...v2.33.3) (2026-01-22)


### Bug Fixes

* implement graceful recovery for lock poisoning ([#263](https://github.com/hawk90/revue/issues/263)) ([4e423d3](https://github.com/hawk90/revue/commit/4e423d32db1d916f6dd4972975368d4b9311969b)), closes [#237](https://github.com/hawk90/revue/issues/237)

## [2.33.2](https://github.com/hawk90/revue/compare/v2.33.1...v2.33.2) (2026-01-21)


### Bug Fixes

* **ci:** remove broken report_failure job ([b53c86c](https://github.com/hawk90/revue/commit/b53c86c0921271d4f35914910a14251d3ad890d4))
* replace panics with proper error handling and fix flaky tests ([#259](https://github.com/hawk90/revue/issues/259)) ([840f937](https://github.com/hawk90/revue/commit/840f93703a3ef0abdf20a5019620ca6dd7bc6978))

## [2.33.1](https://github.com/hawk90/revue/compare/v2.33.0...v2.33.1) (2026-01-21)


### Bug Fixes

* replace panics with proper error handling and fix flaky tests ([#257](https://github.com/hawk90/revue/issues/257)) ([8bf4c07](https://github.com/hawk90/revue/commit/8bf4c07ce509fc1010b177bf5208bd6d9c59dd1d))

## [2.33.0](https://github.com/hawk90/revue/compare/v2.32.0...v2.33.0) (2026-01-21)


### Features

* **a11y:** add accessibility testing helpers ([83f07ca](https://github.com/hawk90/revue/commit/83f07cad06f646482b67d65cf249a97e90d4b11a))
* **a11y:** add accessibility testing helpers ([ef7dd6b](https://github.com/hawk90/revue/commit/ef7dd6be84a2bab21928cd08680ce861bf51e19d))
* **a11y:** add ARIA attribute generation and modularize accessibility module ([29fde8c](https://github.com/hawk90/revue/commit/29fde8c3adb8abf08a289d2486fda43df19924f8))
* **a11y:** add ARIA attribute generation and modularize accessibility module ([96729ad](https://github.com/hawk90/revue/commit/96729ad618b196352c3ad2491913cd76dd405421))


### Bug Fixes

* handle empty clipboard on Windows and make paste test robust ([32763cc](https://github.com/hawk90/revue/commit/32763ccf9120272b386fcd8717394e0e2d3f9ea3))
* resolve compiler warnings causing CI failures ([fbd0385](https://github.com/hawk90/revue/commit/fbd038560d5ccb12e5bfd0bb599a0181cf1d62c0))
* **test:** remove unused imports in worker tests ([f699c04](https://github.com/hawk90/revue/commit/f699c044ff9ede91541aa3b98874255d4ee4e2b9))

## [2.32.0](https://github.com/hawk90/revue/compare/v2.31.12...v2.32.0) (2026-01-20)


### Features

* **widget:** complete unreachable code and verify implementations ([#220](https://github.com/hawk90/revue/issues/220)) ([edb3757](https://github.com/hawk90/revue/commit/edb3757df789bc40b2159a370163fb59e9dbfa38))

## [2.31.12](https://github.com/hawk90/revue/compare/v2.31.11...v2.31.12) (2026-01-16)


### Bug Fixes

* batch fix 12 critical bugs ([#211](https://github.com/hawk90/revue/issues/211)) ([4ba5f40](https://github.com/hawk90/revue/commit/4ba5f40eae4c3732c533c050e093c49f31c838ef))

## [2.31.11](https://github.com/hawk90/revue/compare/v2.31.10...v2.31.11) (2026-01-16)


### Bug Fixes

* **reactive:** make batch state fully thread-local ([#209](https://github.com/hawk90/revue/issues/209)) ([28ede69](https://github.com/hawk90/revue/commit/28ede690f9e73cf9c1d3c22de152d94f1110ce37)), closes [#152](https://github.com/hawk90/revue/issues/152)

## [2.31.10](https://github.com/hawk90/revue/compare/v2.31.9...v2.31.10) (2026-01-16)


### Bug Fixes

* **reactive:** use thread-safe shared state in use_async_poll ([#207](https://github.com/hawk90/revue/issues/207)) ([2ef5261](https://github.com/hawk90/revue/commit/2ef5261290e32d49cedc74102d9c299ea322a782)), closes [#149](https://github.com/hawk90/revue/issues/149)

## [2.31.9](https://github.com/hawk90/revue/compare/v2.31.8...v2.31.9) (2026-01-16)


### Bug Fixes

* **layout:** use safe i32 to u16 conversion in position offsets ([#205](https://github.com/hawk90/revue/issues/205)) ([2ced2ea](https://github.com/hawk90/revue/commit/2ced2eaa0b1d17feeaa9531db983bba93dc1f3e9)), closes [#150](https://github.com/hawk90/revue/issues/150)

## [2.31.8](https://github.com/hawk90/revue/compare/v2.31.7...v2.31.8) (2026-01-16)


### Bug Fixes

* **render:** prevent integer overflow in Buffer operations near u16::MAX ([#203](https://github.com/hawk90/revue/issues/203)) ([2faec97](https://github.com/hawk90/revue/commit/2faec97009722b3ed32086e791b9f92c7e23d236)), closes [#145](https://github.com/hawk90/revue/issues/145)

## [2.31.7](https://github.com/hawk90/revue/compare/v2.31.6...v2.31.7) (2026-01-16)


### Bug Fixes

* **widget:** prevent panic in Modal when width/height ≤ 2 ([#201](https://github.com/hawk90/revue/issues/201)) ([8708ce9](https://github.com/hawk90/revue/commit/8708ce9b89e9e3adb7c93f18087daf72e1592954)), closes [#154](https://github.com/hawk90/revue/issues/154)

## [2.31.6](https://github.com/hawk90/revue/compare/v2.31.5...v2.31.6) (2026-01-16)


### Bug Fixes

* **widget:** replace unchecked array indexing with bounds-checked access in TextArea ([#196](https://github.com/hawk90/revue/issues/196)) ([f44aa4e](https://github.com/hawk90/revue/commit/f44aa4e1482dc829606792713e313130189b0669)), closes [#144](https://github.com/hawk90/revue/issues/144)

## [2.31.5](https://github.com/hawk90/revue/compare/v2.31.4...v2.31.5) (2026-01-16)


### Bug Fixes

* **reactive:** add Subscription handle to prevent subscriber memory leak ([#189](https://github.com/hawk90/revue/issues/189)) ([c50fdee](https://github.com/hawk90/revue/commit/c50fdee94c7c7073ccacba327114d3f8dad45b3d)), closes [#141](https://github.com/hawk90/revue/issues/141)

## [2.31.4](https://github.com/hawk90/revue/compare/v2.31.3...v2.31.4) (2026-01-16)


### Bug Fixes

* **reactive:** add recursion guard to prevent stack overflow in effect callbacks ([#187](https://github.com/hawk90/revue/issues/187)) ([5d814ee](https://github.com/hawk90/revue/commit/5d814ee0407cf4ccfbef5ffa7821b40deafc5ebb)), closes [#142](https://github.com/hawk90/revue/issues/142)

## [2.31.3](https://github.com/hawk90/revue/compare/v2.31.2...v2.31.3) (2026-01-16)


### Bug Fixes

* **event:** handle FocusGained, FocusLost, and Paste events ([#186](https://github.com/hawk90/revue/issues/186)) ([3d24d7c](https://github.com/hawk90/revue/commit/3d24d7c96cd9042ffdff135a27f2279942c7ba34)), closes [#143](https://github.com/hawk90/revue/issues/143)

## [2.31.2](https://github.com/hawk90/revue/compare/v2.31.1...v2.31.2) (2026-01-16)


### Bug Fixes

* **reactive:** prevent data race in Computed concurrent recomputation ([#173](https://github.com/hawk90/revue/issues/173)) ([ab172d0](https://github.com/hawk90/revue/commit/ab172d0752da7e2af9e4548f5c461302e6c746a0)), closes [#140](https://github.com/hawk90/revue/issues/140)

## [2.31.1](https://github.com/hawk90/revue/compare/v2.31.0...v2.31.1) (2026-01-16)


### Bug Fixes

* **core:** improve error handling and centralize border rendering ([#136](https://github.com/hawk90/revue/issues/136)) ([f5b1262](https://github.com/hawk90/revue/commit/f5b126293389badbcbf9a1c838d923ee40cde7e9)), closes [#133](https://github.com/hawk90/revue/issues/133) [#135](https://github.com/hawk90/revue/issues/135)

## [2.31.0](https://github.com/hawk90/revue/compare/v2.30.0...v2.31.0) (2026-01-16)


### Features

* **a11y:** add screen reader backend integration ([#130](https://github.com/hawk90/revue/issues/130)) ([a954da0](https://github.com/hawk90/revue/commit/a954da0770377fe5ae7c76267b2571400ee75b15)), closes [#26](https://github.com/hawk90/revue/issues/26)

## [2.30.0](https://github.com/hawk90/revue/compare/v2.29.0...v2.30.0) (2026-01-16)


### Features

* add IME, RTL/BiDi, and Sixel/iTerm2 image protocol support ([#128](https://github.com/hawk90/revue/issues/128)) ([92619d3](https://github.com/hawk90/revue/commit/92619d342f26f39ddbb13de817620ceb3951f988)), closes [#7](https://github.com/hawk90/revue/issues/7) [#8](https://github.com/hawk90/revue/issues/8) [#9](https://github.com/hawk90/revue/issues/9)

## [2.29.0](https://github.com/hawk90/revue/compare/v2.28.0...v2.29.0) (2026-01-16)


### Features

* add Time-Travel Debugging, Custom Events, and Gesture Support ([#126](https://github.com/hawk90/revue/issues/126)) ([14740cd](https://github.com/hawk90/revue/commit/14740cd46ae34f7704baba4aa01529d428fa5033))

## [2.28.0](https://github.com/hawk90/revue/compare/v2.27.0...v2.28.0) (2026-01-16)


### Features

* add Context API and Performance Profiler ([#124](https://github.com/hawk90/revue/issues/124)) ([4835fd6](https://github.com/hawk90/revue/commit/4835fd6bc6594c6dd005f3e575e480f5f5973b13))

## [2.27.0](https://github.com/hawk90/revue/compare/v2.26.0...v2.27.0) (2026-01-15)


### Features

* implement HTTP client enhancements, mocking utilities, batched updates, and component picker ([#122](https://github.com/hawk90/revue/issues/122)) ([418cbd5](https://github.com/hawk90/revue/commit/418cbd54ac981bd666320098bed05e3307e6c0a0))

## [2.26.0](https://github.com/hawk90/revue/compare/v2.25.0...v2.26.0) (2026-01-15)


### Features

* **widget:** add CodeEditor and RichTextEditor widgets ([#119](https://github.com/hawk90/revue/issues/119)) ([358d48a](https://github.com/hawk90/revue/commit/358d48a0291fca7080d1b26f907200db0c813780)), closes [#10](https://github.com/hawk90/revue/issues/10) [#11](https://github.com/hawk90/revue/issues/11)
* **widget:** enhance Canvas with arcs, polygons, transforms, and layers ([#120](https://github.com/hawk90/revue/issues/120)) ([c7b69a7](https://github.com/hawk90/revue/commit/c7b69a72c35dfb3cd9d0cde235e2895d681c7a16)), closes [#6](https://github.com/hawk90/revue/issues/6)

## [2.25.0](https://github.com/hawk90/revue/compare/v2.24.0...v2.25.0) (2026-01-15)


### Features

* **widget:** add advanced LogViewer widget ([#117](https://github.com/hawk90/revue/issues/117)) ([dc7c152](https://github.com/hawk90/revue/commit/dc7c152291a687032372248a2986123b88f61345))

## [2.24.0](https://github.com/hawk90/revue/compare/v2.23.0...v2.24.0) (2026-01-15)


### Features

* **widget:** add Sidebar Navigation widget ([#115](https://github.com/hawk90/revue/issues/115)) ([0a68994](https://github.com/hawk90/revue/commit/0a68994f6959db5d6346c7f1c89fcbff5cbddfd6)), closes [#35](https://github.com/hawk90/revue/issues/35)

## [2.23.0](https://github.com/hawk90/revue/compare/v2.22.0...v2.23.0) (2026-01-15)


### Features

* **widget:** add CSV and JSON viewer widgets ([#113](https://github.com/hawk90/revue/issues/113)) ([7d8d9e3](https://github.com/hawk90/revue/commit/7d8d9e3c4ec6193e0ed9545953ddd2483a997780)), closes [#33](https://github.com/hawk90/revue/issues/33) [#34](https://github.com/hawk90/revue/issues/34)

## [2.22.0](https://github.com/hawk90/revue/compare/v2.21.0...v2.22.0) (2026-01-15)


### Features

* **widget:** add Combobox widget with multi-select and filtering ([#111](https://github.com/hawk90/revue/issues/111)) ([9a61343](https://github.com/hawk90/revue/commit/9a6134353cb426dee8b30c09ef3541c3ad75af52)), closes [#20](https://github.com/hawk90/revue/issues/20)

## [2.21.0](https://github.com/hawk90/revue/compare/v2.20.0...v2.21.0) (2026-01-15)


### Features

* **widget:** add ToastQueue for centralized toast management ([#107](https://github.com/hawk90/revue/issues/107)) ([61baed0](https://github.com/hawk90/revue/commit/61baed02ed55cbf7ea50361ca97f78b918364058))

## [2.20.0](https://github.com/hawk90/revue/compare/v2.19.0...v2.20.0) (2026-01-15)


### Features

* **widget:** add Popover widget for anchor-positioned overlays ([#106](https://github.com/hawk90/revue/issues/106)) ([6228aab](https://github.com/hawk90/revue/commit/6228aab28cb5b780f994233bc7e45b175a8b7c54))


### Bug Fixes

* **test:** eliminate race condition in worker pool priority test ([#108](https://github.com/hawk90/revue/issues/108)) ([ba7e519](https://github.com/hawk90/revue/commit/ba7e519875a5da092283aa72ab594bf752cb28ec))

## [2.19.0](https://github.com/hawk90/revue/compare/v2.18.0...v2.19.0) (2026-01-15)


### Features

* **core:** add debounce and throttle utilities ([#104](https://github.com/hawk90/revue/issues/104)) ([bfc561d](https://github.com/hawk90/revue/commit/bfc561dd2dbcb83fa58f221cbc01941494a3eca7))

## [2.18.0](https://github.com/hawk90/revue/compare/v2.17.0...v2.18.0) (2026-01-15)


### Features

* **widget:** add EmptyState widget for no-data scenarios ([#102](https://github.com/hawk90/revue/issues/102)) ([91351ab](https://github.com/hawk90/revue/commit/91351abd1ed51ff98438c30ee9a3b95d52f0224a))

## [2.17.0](https://github.com/hawk90/revue/compare/v2.16.0...v2.17.0) (2026-01-09)


### Features

* **widget:** add chart widgets (PieChart, ScatterChart, Histogram, BoxPlot) ([#99](https://github.com/hawk90/revue/issues/99)) ([9ab48d4](https://github.com/hawk90/revue/commit/9ab48d4ed649d7d161f1edb98487e9c8f1cb603c)), closes [#12](https://github.com/hawk90/revue/issues/12) [#13](https://github.com/hawk90/revue/issues/13) [#14](https://github.com/hawk90/revue/issues/14) [#15](https://github.com/hawk90/revue/issues/15) [#36](https://github.com/hawk90/revue/issues/36)

## [2.16.0](https://github.com/hawk90/revue/compare/v2.15.0...v2.16.0) (2026-01-09)


### Features

* **widget:** add TextArea Find/Replace and Multiple Cursors support ([8691ccb](https://github.com/hawk90/revue/commit/8691ccbc5097372bd97e9b7bead7c3045309a268))

## [2.15.0](https://github.com/hawk90/revue/compare/v2.14.0...v2.15.0) (2026-01-08)


### Features

* **widget:** add Footnotes and Admonition support for Markdown ([#96](https://github.com/hawk90/revue/issues/96)) ([c6b83c0](https://github.com/hawk90/revue/commit/c6b83c0ec5a6d4c97fde6fd0364e864e4dd8cf95)), closes [#47](https://github.com/hawk90/revue/issues/47) [#49](https://github.com/hawk90/revue/issues/49)

## [2.14.0](https://github.com/hawk90/revue/compare/v2.13.1...v2.14.0) (2026-01-08)


### Features

* **widget:** add DataGrid tree grid, export, and footer features ([#94](https://github.com/hawk90/revue/issues/94)) ([e282dcc](https://github.com/hawk90/revue/commit/e282dccc20254afbcddfa9ad5cbe7f40f133738d)), closes [#16](https://github.com/hawk90/revue/issues/16) [#17](https://github.com/hawk90/revue/issues/17) [#18](https://github.com/hawk90/revue/issues/18)

## [2.13.1](https://github.com/hawk90/revue/compare/v2.13.0...v2.13.1) (2026-01-08)


### Bug Fixes

* **ci:** run only coverage on main branch push ([#92](https://github.com/hawk90/revue/issues/92)) ([91c3a85](https://github.com/hawk90/revue/commit/91c3a859d4a096c57ca9ee01bd381cbee6f46071))

## [2.13.0](https://github.com/hawk90/revue/compare/v2.12.0...v2.13.0) (2026-01-08)


### Features

* **widget:** add NumberInput, MultiSelect, and RangePicker widgets ([#90](https://github.com/hawk90/revue/issues/90)) ([c19729d](https://github.com/hawk90/revue/commit/c19729dc05f4adf44ba98c46b56a891d78f827af))

## [2.12.0](https://github.com/hawk90/revue/compare/v2.11.0...v2.12.0) (2026-01-08)


### Features

* **widget:** add DataGrid column resize, reorder, and freeze ([#87](https://github.com/hawk90/revue/issues/87)) ([b4f673a](https://github.com/hawk90/revue/commit/b4f673ad638db245e50414d636470fef1119fce6))

## [2.11.0](https://github.com/hawk90/revue/compare/v2.10.0...v2.11.0) (2026-01-07)


### Features

* **widget:** add DateTimePicker widget ([#83](https://github.com/hawk90/revue/issues/83)) ([47ab075](https://github.com/hawk90/revue/commit/47ab075ed0a9dac2412c1241807e19f24c920aa3)), closes [#46](https://github.com/hawk90/revue/issues/46)

## [2.10.0](https://github.com/hawk90/revue/compare/v2.9.1...v2.10.0) (2026-01-07)


### Features

* **widget:** add Card widget for structured content layout ([#79](https://github.com/hawk90/revue/issues/79)) ([3109241](https://github.com/hawk90/revue/commit/31092419cd00463ba5aa8997e660bf283047a632)), closes [#40](https://github.com/hawk90/revue/issues/40)

## [2.9.1](https://github.com/hawk90/revue/compare/v2.9.0...v2.9.1) (2026-01-07)


### Bug Fixes

* **widget:** handle wide characters correctly in Callout and StatusIndicator ([#77](https://github.com/hawk90/revue/issues/77)) ([9c7771c](https://github.com/hawk90/revue/commit/9c7771c18f37542a6739ba0d6ddab2d6f6e47c36))

## [2.9.0](https://github.com/hawk90/revue/compare/v2.8.0...v2.9.0) (2026-01-07)


### Features

* **widget:** add StatusIndicator widget for availability states ([#75](https://github.com/hawk90/revue/issues/75)) ([5f037cf](https://github.com/hawk90/revue/commit/5f037cfb82432c4495e65455b0f81eb0cdd4ca6d))

## [2.8.0](https://github.com/hawk90/revue/compare/v2.7.0...v2.8.0) (2026-01-07)


### Features

* **widget:** add Callout widget for info highlight blocks ([#73](https://github.com/hawk90/revue/issues/73)) ([bc02240](https://github.com/hawk90/revue/commit/bc02240ac2025f8731a9d1b1ab72e5989a280841))

## [2.7.0](https://github.com/hawk90/revue/compare/v2.6.0...v2.7.0) (2026-01-07)


### Features

* **widget:** add Alert widget ([#71](https://github.com/hawk90/revue/issues/71)) ([6eae377](https://github.com/hawk90/revue/commit/6eae3773747fa767d626d914ba83fd76caf854c9)), closes [#41](https://github.com/hawk90/revue/issues/41)

## [2.6.0](https://github.com/hawk90/revue/compare/v2.5.1...v2.6.0) (2026-01-07)


### Features

* **widget:** add Collapsible widget ([#69](https://github.com/hawk90/revue/issues/69)) ([4bb7b73](https://github.com/hawk90/revue/commit/4bb7b7376bd09c76c68ce68f3111208addd22d7f)), closes [#48](https://github.com/hawk90/revue/issues/48)

## [2.5.1](https://github.com/hawk90/revue/compare/v2.5.0...v2.5.1) (2026-01-07)


### Bug Fixes

* **widget:** handle wide characters correctly in draw_text functions ([#67](https://github.com/hawk90/revue/issues/67)) ([85dceb7](https://github.com/hawk90/revue/commit/85dceb72d2072cd29b692b9f7ae532c718d51e65))

## [2.5.0](https://github.com/hawk90/revue/compare/v2.4.0...v2.5.0) (2026-01-06)


### Features

* **widget:** add Justify text alignment ([#65](https://github.com/hawk90/revue/issues/65)) ([bf1c27d](https://github.com/hawk90/revue/commit/bf1c27dd049e726f669f853ba74fba73fc4bf6ba)), closes [#50](https://github.com/hawk90/revue/issues/50)

## [2.4.0](https://github.com/hawk90/revue/compare/v2.3.0...v2.4.0) (2026-01-05)


### Features

* **widget:** add OSC 66 text sizing support for BigText ([#117](https://github.com/hawk90/revue/issues/117)) ([ce22714](https://github.com/hawk90/revue/commit/ce22714cb489e8b6e7051dc85f3b5c14e37e25cf)), closes [#57](https://github.com/hawk90/revue/issues/57)

## [2.3.0](https://github.com/hawk90/revue/compare/v2.2.0...v2.3.0) (2026-01-05)


### Features

* **widget:** add virtual scroll support to DataGrid ([#115](https://github.com/hawk90/revue/issues/115)) ([cdf6022](https://github.com/hawk90/revue/commit/cdf6022a621a92fa070e204f2c60812198fd1152))

## [2.2.0](https://github.com/hawk90/revue/compare/v2.1.0...v2.2.0) (2026-01-05)


### Features

* **examples:** add form_validation example ([#56](https://github.com/hawk90/revue/issues/56)) ([#105](https://github.com/hawk90/revue/issues/105)) ([d4f25c9](https://github.com/hawk90/revue/commit/d4f25c933f4f1891b5b578c1c1e5d9694ff402fc))

## [2.1.0](https://github.com/hawk90/revue/compare/v2.0.4...v2.1.0) (2026-01-05)


### Features

* **form:** refactor Form API with Signal-based reactivity ([#103](https://github.com/hawk90/revue/issues/103)) ([bf955cf](https://github.com/hawk90/revue/commit/bf955cfb7b275094d9bfcec6316563b500293669))


### Bug Fixes

* **docs:** align theme signal documentation with implementation ([#95](https://github.com/hawk90/revue/issues/95)) ([a4ff194](https://github.com/hawk90/revue/commit/a4ff19417473f76eadb6ebfd148214f71961dc59)), closes [#64](https://github.com/hawk90/revue/issues/64)
* **docs:** unify widget count to 80+ across all documentation ([#94](https://github.com/hawk90/revue/issues/94)) ([6dea979](https://github.com/hawk90/revue/commit/6dea97978d7342332b82487c41f7efc331ae21e4)), closes [#60](https://github.com/hawk90/revue/issues/60)

## [2.0.4](https://github.com/hawk90/revue/compare/v2.0.3...v2.0.4) (2026-01-05)


### Bug Fixes

* **ci:** use stable rust toolchain instead of non-existent 1.100 ([7fb6f37](https://github.com/hawk90/revue/commit/7fb6f37fbbb9d57a7a8e1115f28b74412a3d42a8))
* consistent lock poisoning recovery across codebase ([ba8003e](https://github.com/hawk90/revue/commit/ba8003e8a2f34a693239330259dd7fd6d99fbbb3))
* consistent lock poisoning recovery across codebase ([1809de5](https://github.com/hawk90/revue/commit/1809de56ec67a3cbb8b36fd26ae78d077e51cfef)), closes [#63](https://github.com/hawk90/revue/issues/63)

## [2.0.3](https://github.com/hawk90/revue/compare/v2.0.2...v2.0.3) (2026-01-05)


### Bug Fixes

* **examples:** handle unicode properly in text_editor ([7a83d19](https://github.com/hawk90/revue/commit/7a83d197e310a44aaaf2c28d53719b69800c57f4)), closes [#66](https://github.com/hawk90/revue/issues/66)

## [2.0.2](https://github.com/hawk90/revue/compare/v2.0.1...v2.0.2) (2026-01-04)


### Bug Fixes

* connect AppBuilder hot_reload/devtools flags to actual functionality ([#76](https://github.com/hawk90/revue/issues/76)) ([87490ea](https://github.com/hawk90/revue/commit/87490ead1759fb6b52f9c545698bd5425def1d06))
* update documentation to match actual API ([#75](https://github.com/hawk90/revue/issues/75)) ([e9568c4](https://github.com/hawk90/revue/commit/e9568c43a25baaf6b4fd6f92643e89748353fec0)), closes [#59](https://github.com/hawk90/revue/issues/59)

## [2.0.1](https://github.com/hawk90/revue/compare/v2.0.0...v2.0.1) (2026-01-03)


### Bug Fixes

* **ci:** improve release workflow and trusted publishing setup


## [2.0.0](https://github.com/hawk90/revue/compare/v1.0.8...v2.0.0) (2026-01-03)


### ⚠ BREAKING CHANGES

* v2.0.0 - Optional deps, widgets, and maintenance CI ([#26](https://github.com/hawk90/revue/issues/26))

### Features

* v2.0.0 - Optional deps, widgets, and maintenance CI ([#26](https://github.com/hawk90/revue/issues/26)) ([4f39f03](https://github.com/hawk90/revue/commit/4f39f036ae0d8da7b9401b9b7298908a847f275b))


### Bug Fixes

* **ci:** add commitlint config and update typos ignore list ([#30](https://github.com/hawk90/revue/issues/30)) ([c6c6457](https://github.com/hawk90/revue/commit/c6c6457112a02ad80f92b7151a50bb3a095f7d73))
* clippy warnings and format issues ([#28](https://github.com/hawk90/revue/issues/28)) ([f555351](https://github.com/hawk90/revue/commit/f555351a7d0265dce24313429540d32100b8fa26))

## [1.0.8](https://github.com/hawk90/revue/compare/v1.0.7...v1.0.8) (2026-01-03)


### Bug Fixes

* **docs:** correct GitHub URL and remove broken links ([9cb5684](https://github.com/hawk90/revue/commit/9cb56846f44d487c75b818fddee9a26448972e15))
* include examples and benches in published package ([8465bd0](https://github.com/hawk90/revue/commit/8465bd083ecd86e6214dbc1adc0a16257dfa4b85))
* prefix unused variable with underscore ([c0d956c](https://github.com/hawk90/revue/commit/c0d956caef0a1b6ac64731ddc7a03a4dbb11dba5))
* resolve clippy warnings in examples ([12da1f6](https://github.com/hawk90/revue/commit/12da1f645bc105a4c558ae9fd5d212b33585d38f))

## [1.0.7](https://github.com/hawk90/revue/compare/v1.0.6...v1.0.7) (2026-01-03)


### Bug Fixes

* use API token for crates.io publish ([b939f43](https://github.com/hawk90/revue/commit/b939f432eb8eb7b65448630ff812d7be1c9553b1))

## [1.0.6](https://github.com/hawk90/revue/compare/v1.0.5...v1.0.6) (2026-01-03)


### Bug Fixes

* remove environment from publish job for trusted publishing ([2f24c9d](https://github.com/hawk90/revue/commit/2f24c9dc753e50be1b000e2cd90c8ce3241fddc0))

## [1.0.5](https://github.com/hawk90/revue/compare/v1.0.4...v1.0.5) (2026-01-03)


### Bug Fixes

* add codecov token to coverage job ([47b0334](https://github.com/hawk90/revue/commit/47b033498bbb8199db2c16a1a8eff7c06f27e8ca))
* configure trusted publishing for crates.io ([b016f41](https://github.com/hawk90/revue/commit/b016f411a7b4f2ea1de3f77039fb21b7d8ee3956))

## [1.0.4](https://github.com/hawk90/revue/compare/v1.0.3...v1.0.4) (2026-01-03)


### Bug Fixes

* remove binary build for library crate ([0980f08](https://github.com/hawk90/revue/commit/0980f0888cfd88a3bd0f682766180f5d25497cd0))

## [1.0.3](https://github.com/hawk90/revue/compare/v1.0.2...v1.0.3) (2026-01-03)


### Bug Fixes

* mark flaky accessibility test as ignored ([38d001c](https://github.com/hawk90/revue/commit/38d001c1562cc2a96fa7d230d180664ff2246ad0))

## [1.0.2](https://github.com/hawk90/revue/compare/v1.0.1...v1.0.2) (2026-01-03)


### Bug Fixes

* correct Quick Start anchor link in README ([8d98b4b](https://github.com/hawk90/revue/commit/8d98b4b0dca6339ba80d918f2defd2562a601c43))

## [1.0.1](https://github.com/hawk90/revue/compare/v1.0.0...v1.0.1) (2026-01-03)


### Bug Fixes

* add allow(dead_code) to test functions and adjust banner size ([31fa7a9](https://github.com/hawk90/revue/commit/31fa7a9e5c78e78d9c59d5fdc32297ffe5cdd725))
* add allow(dead_code) to test structs ([99e16bc](https://github.com/hawk90/revue/commit/99e16bc201f56fe97ba68eb55f5491721529cfd5))
* add fxhash and zune-jpeg version advisories ([b0c79bd](https://github.com/hawk90/revue/commit/b0c79bd42c92b4c7c8d3b63b46273363ff6f6f20))
* add missing licenses and relax FPS test threshold ([fd054b4](https://github.com/hawk90/revue/commit/fd054b40e4da7787257996939553183e7febc5a2))
* add poison recovery to Effect callback handling ([38dfa12](https://github.com/hawk90/revue/commit/38dfa124c4c5404cb8b1e7fc7762fe0a58990132))
* **ci:** remove missing labels from dependabot ([1889bdd](https://github.com/hawk90/revue/commit/1889bdd2adac56292be1cf500a9f237716c617aa))
* **ci:** skip commitlint on initial push ([950463d](https://github.com/hawk90/revue/commit/950463dd48585c0d860b6c17d78e69213804a194))
* **ci:** update deny.toml for cargo-deny v0.18+ ([7f2ec16](https://github.com/hawk90/revue/commit/7f2ec16fa93ae67d2cd3b5483c12eb5bcbaa7d95))
* **ci:** update deny.toml for cargo-deny v0.18+ compatibility ([fd9fbad](https://github.com/hawk90/revue/commit/fd9fbad20589261d4b694bb140ff3409d742e7d2))
* downgrade zune-jpeg to 0.4.21 for MSRV compatibility ([50f9d10](https://github.com/hawk90/revue/commit/50f9d10e0d325639809f8d3e713e0d016aa07763))
* ignore flaky test and add CI job dependencies ([b1f7bdd](https://github.com/hawk90/revue/commit/b1f7bdd2868a82ccfc7b4e39e87e1142a92bd6ee))
* ignore unmaintained advisories and update CI badges ([35c0db1](https://github.com/hawk90/revue/commit/35c0db1c8820570748979d322870b5a0aad9847d))
* resolve all example warnings for CI ([4fa0360](https://github.com/hawk90/revue/commit/4fa03602991088e826df4c5738936460491b6ba8))
* resolve CI failures across all platforms ([e654e23](https://github.com/hawk90/revue/commit/e654e235a85370f8be49997f08daac3582610212))
* resolve CI failures and reorganize workflow ([2df63d6](https://github.com/hawk90/revue/commit/2df63d632970cf9ac55ab0d534c4b764abc15f69))
* resolve clippy warnings (impl derive, repeat_n, div_ceil) ([e17d8d8](https://github.com/hawk90/revue/commit/e17d8d859e9531bed2aedf7d1a445638f2b7ae39))
* resolve clippy warnings and flaky test issues ([5d3ab22](https://github.com/hawk90/revue/commit/5d3ab22625644f724281901d2cb05c3f954999bd))
* resolve critical bugs and improve code quality ([eef7b15](https://github.com/hawk90/revue/commit/eef7b15947f76335c343389b1db136d0868b29d1))
* resolve doc links and security workflow ([bc12246](https://github.com/hawk90/revue/commit/bc1224663d1f510eb06d174644dc890906428eed))
* resolve doc warnings and update MSRV to 1.85 ([ed7cfbf](https://github.com/hawk90/revue/commit/ed7cfbfaa7ca808cbfe63f8ae155c7f67c15a3a3))
* update to taffy 0.9.2 API and remove dead_code allow ([e919b41](https://github.com/hawk90/revue/commit/e919b41a15f70410313ec35e1962d7433ac4d57c))

## [Unreleased]

## [1.0.0] - 2026-01-02

### Highlights

**Revue 1.0 is here!** After 10 releases of iterative development, Revue is now production-ready.

### Added

- **Production Ready**
  - Stable API with semantic versioning guarantee
  - Complete documentation with tutorials and guides
  - 80%+ test coverage with visual regression testing
  - Cross-platform support (Linux, macOS, Windows)

### Changed

- **API Stabilization**
  - Removed all deprecated APIs for clean 1.0 release
  - Finalized widget constructor patterns
  - Stabilized reactive system API

### Removed

- `Runtime` struct (deprecated since v0.8.0) - use `App::builder()` instead

### Migration from v0.9.0

No breaking changes from v0.9.0. Simply update your `Cargo.toml`:

```toml
[dependencies]
revue = "1.0"
```

## [0.9.0] - 2026-01-02

### Added

- **Documentation**
  - Complete tutorial series (Getting Started, Counter, Todo)
  - Comprehensive guides:
    - Styling Guide - CSS, variables, themes, transitions
    - State Management Guide - Signals, computed, effects, async
    - Testing Guide - Pilot framework, snapshots, visual testing
    - Performance Guide - Optimization, profiling, memory
    - Accessibility Guide - WCAG, focus management, screen readers

### Changed

- Updated tutorials to use correct v0.9 API patterns
- Fixed API examples in documentation

## [0.8.0] - 2026-01-02

### Added

- **API Stabilization**
  - `View` implementation for `Box<dyn View>` enabling boxed views as children
  - Migration guide documentation (`docs/migration/v0.8.0.md`)
  - Property-based tests using proptest for core components

- **Testing Improvements**
  - 11 new property-based tests for Rect, Color, and Signal
  - Proptest integration for fuzz testing

### Changed

- **Widget API Consistency**
  - Fixed gallery example to use correct widget APIs
  - Documented constructor patterns (convenience vs builder)

### Fixed

- Gallery example compilation errors with correct API usage
- Border widget usage patterns (Border::rounded().child())
- Checkbox, Switch, and Gauge API usage

## [0.7.0] - 2026-01-02

### Added

- **Plugin CLI Commands**
  - `revue plugin list` - List installed plugins
  - `revue plugin search <query>` - Search crates.io for plugins
  - `revue plugin install <name>` - Install a plugin
  - `revue plugin info <name>` - Show plugin information
  - `revue plugin new <name>` - Create new plugin project

- **VS Code Extension** (`extensions/vscode/`)
  - Revue CSS syntax highlighting
  - 25+ Rust widget snippets (vstack, hstack, border, button, input, etc.)
  - CSS snippets for Revue-specific properties
  - Language configuration for `.rcss` files

- **Zed Extension** (`extensions/zed/`)
  - Revue CSS language support
  - Syntax highlighting via tree-sitter
  - Language configuration

- **Online Playground** (`playground/`)
  - WASM-based terminal emulator
  - Live code editing with syntax highlighting
  - Example templates (Hello World, Counter, Todo, Dashboard)
  - Share functionality via URL

- **Theme Builder** (`tools/theme-builder/`)
  - Interactive TUI for creating themes
  - Live preview of color changes
  - Preset themes (Tokyo Night, Dracula, Nord, Gruvbox, Catppuccin)
  - CSS export with full widget styles

### Changed

- CLI updated with ureq and serde_json for HTTP API calls
- Plugin ecosystem now supports crates.io discovery

## [0.6.0] - 2026-01-02

*Note: v0.5.0 features were merged into v0.6.0 release*

### v0.5.0 Features (DX & Testing)

- **Visual Regression Testing**
  - `VisualTest` for pixel-perfect UI comparisons
  - `VisualCapture` with color, style, and text capture
  - `VisualDiff` for detailed difference reporting
  - Golden file serialization/deserialization
  - Color tolerance for fuzzy matching
  - `REVUE_UPDATE_VISUALS=1` for updating golden files

- **CI Integration**
  - `CiEnvironment` with auto-detection for GitHub Actions, GitLab CI, CircleCI, Travis CI, Jenkins, Azure Pipelines
  - `TestReport` with markdown generation
  - GitHub Actions annotations for test failures
  - Artifact collection for failed tests
  - Branch, commit, PR detection

- **DevTools**
  - `Inspector` - Widget tree viewer
  - `StateDebugger` - Reactive state viewer
  - `StyleInspector` - CSS style inspector with property sources
  - `EventLogger` - Event stream logger with filtering
  - Tabbed panel UI with position options (Right, Bottom, Left, Overlay)
  - F12 toggle support

- **Performance Profiler**
  - `Profiler` with hierarchical timing
  - `profile()` macro for easy instrumentation
  - Statistics: count, total, min, max, average
  - Global profiler instance
  - Report generation

- **Examples & Gallery**
  - 22+ example applications
  - Widget gallery (`gallery.rs`)
  - Dashboard, IDE, chat, todo examples

### Added

- **Drag & Drop System**
  - `DragContext` for managing drag state and data transfer
  - `Draggable` trait for widgets that can be dragged
  - `DragData` with type-erased payload and MIME types
  - `DropZone` widget for drop targets with visual feedback
  - `SortableList` widget for reorderable lists
  - `DragState` enum: Idle, Dragging, Over, Dropped

- **Resize & Layout**
  - `Resizable` widget wrapper for dynamic sizing
  - `ResizeHandle` with 8 directions (corners + edges)
  - Aspect ratio preservation and grid snapping
  - `Breakpoints` system for responsive layouts (XS, SM, MD, LG, XL)
  - `ResponsiveValue<T>` for breakpoint-aware values
  - `MediaQuery` for width/height-based conditionals

- **Focus Management**
  - Nested focus traps with `push_trap()` / `pop_trap()`
  - Focus restoration with `release_trap_and_restore()`
  - `FocusTrap` helper struct with RAII-style cleanup
  - `FocusTrapConfig` for customizing trap behavior
  - `trap_depth()` for querying nesting level

- **Performance Optimizations**
  - `VirtualList` variable height support with `HeightCalculator`
  - Binary search for O(log n) row lookup in virtual lists
  - `ScrollMode` (Item, Pixel) and `ScrollAlignment` options
  - `jump_to()`, `scroll_by()`, `scroll_position()` methods
  - Lazy loading patterns: `LazyData`, `LazyReloadable`, `LazySync`
  - `PagedData` for paginated datasets
  - `ProgressiveLoader` for chunked loading
  - `RenderBatch` for batched terminal operations
  - `RenderOp` enum for optimized render commands
  - Consecutive cell merging into text operations
  - Object pooling: `ObjectPool<T>`, `SyncObjectPool<T>`
  - `BufferPool` for render buffer reuse
  - `StringPool` / `SyncStringPool` for string interning
  - `VecPool<T>` for vector reuse
  - `Pooled<T>` RAII guard for automatic pool return
  - `PoolStats` for monitoring cache hit rates

### Changed

- Prelude now exports drag/drop, resize, and lazy loading types
- `FocusManager` supports nested traps with stack-based management
- Widget module exports `DropZone`, `SortableList`, `Resizable`
- Layout module exports `Breakpoints`, `ResponsiveValue`, `MediaQuery`
- Patterns module exports lazy loading types and constructors
- Render module exports `RenderBatch`, `RenderOp`, `BatchStats`
- DOM module exports pooling types

## [0.4.0] - 2026-01-02

### Added

- **Thread-Safe Reactive System**
  - `Signal<T>` now uses `Arc<RwLock<T>>` for thread-safety
  - Async hooks: `use_async()`, `use_async_poll()`, `use_async_immediate()`
  - `AsyncState` and `AsyncResult` types for async operations
  - Thread-safe tracker, effect, and computed primitives

- **Accessibility System**
  - High-contrast themes: `HighContrastDark`, `HighContrastLight` (WCAG AAA compliant)
  - `BuiltinTheme::accessibility()` and `is_accessibility()` helpers
  - Focus indicator rendering: `draw_focus_ring()`, `draw_focus_underline()`, `draw_focus_marker()`
  - `FocusStyle` enum: Solid, Rounded, Double, Dotted, Bold, Ascii
  - Screen reader announcements: `announce()`, `announce_now()`, `take_announcements()`
  - Widget-specific helpers: `announce_button_clicked()`, `announce_checkbox_changed()`, etc.
  - Preference functions: `prefers_reduced_motion()`, `is_high_contrast()`

- **Animation Engine**
  - `KeyframeAnimation` - CSS @keyframes style with percentage-based keyframes
  - `CssKeyframe` for defining property values at each percentage
  - `AnimationDirection`: Normal, Reverse, Alternate, AlternateReverse
  - `AnimationFillMode`: None, Forwards, Backwards, Both
  - `Stagger` for staggered animation delays across multiple elements
  - `AnimationGroup` for parallel/sequential animation coordination
  - `Choreographer` for managing multiple named animation sets
  - `widget_animations` module with pre-built effects:
    - `fade_in()`, `fade_out()`, `slide_in_left/right/top/bottom()`
    - `scale_up()`, `scale_down()`, `bounce()`, `shake()`
    - `pulse()`, `blink()`, `spin()`, `cursor_blink()`
    - `toast_enter()`, `toast_exit()`, `modal_enter()`, `modal_exit()`
    - `shimmer()` for loading effects

- **Reduced Motion Support**
  - `should_skip_animation()` - check if animations should be skipped
  - `effective_duration()` - returns zero duration when reduced motion preferred
  - All animations automatically respect user's reduced motion preference
  - `TransitionManager` skips transitions when reduced motion is enabled

### Changed

- Prelude now exports animation types and accessibility functions
- `Signal::new()` returns thread-safe signal usable across threads
- All reactive primitives support concurrent access

## [0.3.0] - 2026-01-02

### Added

- **Plugin System**
  - `Plugin` trait with lifecycle hooks: `on_init`, `on_mount`, `on_tick`, `on_unmount`
  - `PluginContext` for plugin data storage and cross-plugin communication
  - `PluginRegistry` for managing plugin ordering by priority
  - Built-in plugins: `LoggerPlugin`, `PerformancePlugin`
  - `App::builder().plugin()` method for registering plugins
  - Plugin styles collected and merged with app stylesheet

- **Runtime Theme Switching**
  - Signal-based theme system via `use_theme()` returning `Signal<Theme>`
  - Theme functions: `set_theme()`, `set_theme_by_id()`, `toggle_theme()`, `cycle_theme()`
  - Theme registration: `register_theme()`, `get_theme()`, `theme_ids()`
  - `theme_to_css_variables()` for generating CSS variable stylesheets
  - `ThemePicker` widget for interactive theme selection

- **New Patterns**
  - `SearchState` for list filtering with fuzzy/contains/prefix/exact modes
  - `FormState` with field validation, focus navigation, and submit handling
  - `FormField` with validators: required, min/max length, email, numeric, custom
  - `NavigationState` for browser-like history with back/forward navigation
  - `Route` with path matching and parameters
  - `build_breadcrumbs()` helper for navigation trails

- **CLI Enhancements**
  - `revue add <component>` command for generating component templates
    - Components: search, form, navigation, modal, toast, command-palette, table, tabs
  - `revue benchmark` command for running Criterion benchmarks
  - Component templates with full working examples

### Changed

- Prelude now exports theme functions and new pattern types
- Widget module exports `ThemePicker` and `theme_picker()` constructor
- Patterns module exports search, form, and navigation types

## [0.2.0] - 2025-01-02

### Added

- **Testing Infrastructure**
  - Expanded widget snapshot tests from 29 to 65 test cases
  - Criterion benchmarks for DOM, CSS, Layout, and Rendering
  - DOM benchmark measuring incremental build performance

- **Performance Optimizations**
  - Incremental DOM build: reuses existing nodes by ID or position
    - 2% faster for 10 children
    - 36% faster for 50 children
    - 54% faster for 100 children
  - Node-aware transition tracking for partial rendering
  - Style cache preservation for unchanged nodes

- **Transition System Enhancements**
  - `TransitionManager::start_for_node()` for element-specific transitions
  - `TransitionManager::active_node_ids()` for partial rendering optimization
  - `TransitionManager::get_for_node()` and `current_values_for_node()`

- **DOM Renderer Methods**
  - `DomRenderer::invalidate()` to force fresh rebuild
  - `DomRenderer::build_incremental()` for efficient updates

### Changed

- `DomRenderer::build()` now performs incremental updates when possible
- Transition updates now process both legacy and node-aware transitions
- Dirty rect calculation uses node-specific areas for active transitions

### Fixed

- Documentation links with proper module prefixes (`widget::`, `app::`, etc.)
- Escaped brackets in widget documentation (checkbox, radio, switch)
- Ambiguous doc links using `mod@` prefix
- Missing `keys` module export in patterns

## [0.1.0] - 2024-XX-XX

### Added

- Core rendering engine with double buffering
- CSS parser with variables, selectors, transitions, and animations
- Flexbox layout powered by taffy
- Reactive state management (Signal, Computed, Effect)
- 70+ widgets
  - Layout: Stack, Grid, Scroll, Tabs, Accordion, Splitter
  - Input: Input, TextArea, Select, Checkbox, Switch, Slider, ColorPicker
  - Display: Text, RichText, Markdown, Table, Progress, Badge, Image
  - Feedback: Modal, Toast, Notification, Tooltip
  - Data Viz: BarChart, LineChart, Sparkline, Heatmap
  - Advanced: Terminal, Vim mode, AI Streaming, Mermaid diagrams
- Hot reload for CSS files
- Widget inspector (devtools)
- Snapshot testing utilities
- Built-in themes (Dracula, Nord, Monokai, Gruvbox, Catppuccin)
- Kitty graphics protocol support for images
- Unicode and emoji support
- Clipboard integration
- i18n support

[Unreleased]: https://github.com/hawk90/revue/compare/v1.0.0...HEAD
[1.0.0]: https://github.com/hawk90/revue/compare/v0.9.0...v1.0.0
[0.9.0]: https://github.com/hawk90/revue/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/hawk90/revue/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/hawk90/revue/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/hawk90/revue/compare/v0.4.0...v0.6.0
[0.4.0]: https://github.com/hawk90/revue/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/hawk90/revue/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/hawk90/revue/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/hawk90/revue/releases/tag/v0.1.0
