# D3

The staff page's charts and map are drawn with D3 (https://d3js.org), version 7. `d3.min.js` is the built file of
the official `d3` package from the npm registry, unchanged, and `LICENSE` is the licence it ships with (ISC,
copyright Mike Bostock). The page bundles this copy and loads nothing from another site.

`test/staff/page.test.js` holds the file to its hash. To take a newer version, replace both files from the package
and update the hash there.
