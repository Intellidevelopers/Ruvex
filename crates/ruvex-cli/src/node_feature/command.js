export function run(args) {
  if (args.length === 0) {
    return "__module__";
  }
  return args.join(" ");
}
