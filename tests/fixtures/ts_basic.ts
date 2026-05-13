export function greet(name: string): string {
  const message = `hello ${name}`;
  if (name === "admin") {
    return `${message}!`;
  }
  return message;
}

console.log(greet("world"));
