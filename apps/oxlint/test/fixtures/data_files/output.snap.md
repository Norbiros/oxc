# Exit code
1

# stdout
```
  x data-files-plugin(no-bad): Unexpected bad
   ,-[files/Dockerfile:1:6]
 1 | FROM bad
   :      ^^^
   `----

  x data-files-plugin(no-bad): Unexpected bad
   ,-[files/package.json:2:12]
 1 | {
 2 |   "name": "bad"
   :            ^^^
 3 | }
   `----

  x data-files-plugin(no-bad): Unexpected bad
   ,-[files/pnpm-workspace.yaml:2:12]
 1 | catalog:
 2 |   żółw: bad
   :         ^^^
   `----

  x data-files-plugin(report-file): Linted by a top-level rule
   ,-[files/src/index.js:1:1]
 1 | ,-> import "./style.css";
 2 | |   import pkg from "../package.json";
 3 | |   import en from "./en.json";
 4 | |   
 5 | `-> export const values = [pkg, en];
   `----

Found 0 warnings and 4 errors.
Finished in Xms on 4 files with 3 rules using X threads.
```

# stderr
```
```
