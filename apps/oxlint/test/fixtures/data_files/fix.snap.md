# Exit code
1

# stdout
```
  x data-files-plugin(report-file): Linted by a top-level rule
   ,-[files/src/index.js:1:1]
 1 | ,-> import "./style.css";
 2 | |   import pkg from "../package.json";
 3 | |   import en from "./en.json";
 4 | |   
 5 | `-> export const values = [pkg, en];
   `----

Found 0 warnings and 1 error.
Finished in Xms on 4 files with 3 rules using X threads.
```

# stderr
```
```

# File altered: files/Dockerfile
```
FROM good

```

# File altered: files/package.json
```
{
  "name": "good"
}

```

# File altered: files/pnpm-workspace.yaml
```
catalog:
  żółw: good

```
