import readline from "readline";

// Bun supports ANSI escape codes for nice colors!
const colors = {
  reset: "\x1b[0m",
  bright: "\x1b[1m",
  dim: "\x1b[2m",
  cyan: "\x1b[36m",
  green: "\x1b[32m",
  yellow: "\x1b[33m",
  magenta: "\x1b[35m",
};

async function main() {
  console.clear();
  console.log(`${colors.cyan}${colors.bright}==========================================${colors.reset}`);
  console.log(`${colors.green}${colors.bright}      BUN STANDALONE TEMPLATE ACTIVE      ${colors.reset}`);
  console.log(`${colors.cyan}${colors.bright}==========================================${colors.reset}`);
  console.log(`\nRuntime:   ${colors.yellow}Bun v${Bun.version}${colors.reset}`);
  console.log(`Platform:  ${colors.yellow}${process.platform} (${process.arch})${colors.reset}`);
  console.log(`Time:      ${colors.yellow}${new Date().toLocaleString()}${colors.reset}`);
  console.log(`\n${colors.dim}This is a compiled standalone executable generated with Bun.${colors.reset}`);
  console.log(`${colors.cyan}------------------------------------------${colors.reset}\n`);

  const rl = readline.createInterface({
    input: process.stdin,
    output: process.stdout
  });

  rl.question("Press [Enter] to exit the application...", () => {
    rl.close();
    console.log(`\nGoodbye!`);
  });
}

main();
