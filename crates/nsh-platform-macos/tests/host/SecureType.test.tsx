// #872: a secure macOS input takes focus from a press and typed text lands,
// while the accessibility tree never exposes what it holds.
import { expect, open, test } from "nsh/test";

test("a press focuses a secure input and typing lands masked", async () => {
  const pin = ["1", "3", "5", "7"].join("");
  const app = await open("./SecureType.tsx", { width: 320, height: 160 });
  await app.press("id:secure-pin");
  await app.waitFor("Focus: yes");
  await app.type("id:secure-pin", pin);
  await app.waitFor("Length: 4");
  await app.waitFor("Presses: 1");

  const value = app.value("id:secure-pin")!;
  const codeTotal = [...value].reduce((total, c) => total + c.charCodeAt(0), 0);
  expect(value.length).toBe(4);
  expect(codeTotal).toBe(208);

  const leaks = (node: unknown): boolean => JSON.stringify(node).includes(pin);
  expect(leaks(app.accessibility("id:secure-pin"))).toBe(false);
  expect(leaks(app.accessibility())).toBe(false);
});
