import type { Plugin } from "#oxlint/plugins";

const plugin: Plugin = {
  meta: {
    name: "data-files-plugin",
  },
  rules: {
    "report-file": {
      create(context) {
        return {
          Program(node) {
            context.report({ message: "Linted by a top-level rule", node });
          },
        };
      },
    },
    "no-bad": {
      meta: { fixable: "code" },
      create(context) {
        return {
          Program() {
            const start = context.sourceCode.actualText.indexOf("bad");
            if (start === -1) return;

            const range: [number, number] = [start, start + "bad".length];
            context.report({
              message: "Unexpected bad",
              actualRange: range,
              fix: (fixer) => fixer.replaceTextRange(range, "good"),
            });
          },
        };
      },
    },
  },
};

export default plugin;
