import { expect, open, test } from "nsh/test";

test("the events of a batch reach the input in array order", async () => {
  const app = await open("./App.tsx");
  // type "12", Backspace, paste "3": any other order ends differently.
  await app.input("id:first", [
    { type: "type", text: "12" },
    { type: "key", key: "Backspace" },
    { type: "paste", text: "3" },
  ]);
  expect(app.value("id:first")).toBe("13");
});

test("a paste before typing lands before it", async () => {
  const app = await open("./App.tsx");
  await app.input("id:first", [
    { type: "paste", text: "ab" },
    { type: "type", text: "cd" },
  ]);
  expect(app.value("id:first")).toBe("abcd");
  await app.input("id:first", [
    { type: "type", text: "X" },
    { type: "key", key: "mod+a" },
    { type: "key", key: "Backspace" },
  ]);
  expect(app.value("id:first")).toBe("");
});

test("control: the first field's edit moves the focus once the app settles", async () => {
  const app = await open("./App.tsx");
  // One ordinary type settles at its end, so the focus move it asked for
  // has happened when the call returns — the probe below really measures
  // the batch holding it back.
  await app.type("id:first", "a");
  expect(app.shows("first=a second= focused=second")).toBe(true);
});

test("nothing settles between the events: a focus move the first edit asks for cannot divert the rest", async () => {
  const app = await open("./App.tsx");
  // The first field moves the focus to the second as soon as it is
  // non-empty. Settling between the keys would send "b" to the second
  // field; typed ahead, the whole batch lands in the first.
  await app.input("id:first", [
    { type: "type", text: "ab" },
  ]);
  expect(app.value("id:first")).toBe("ab");
  expect(app.value("id:second")).toBe("");
});

test("one settle at the end: the batch's end state is on screen when the call returns", async () => {
  const app = await open("./App.tsx");
  await app.input("id:first", [
    { type: "type", text: "ab" },
    { type: "key", key: "Backspace" },
  ]);
  expect(app.shows("first=a second= focused=second")).toBe(true);
});

test("an unknown step type is refused with a message naming it", async () => {
  const app = await open("./App.tsx");
  await expect(() =>
    app.input("id:first", [{ type: "swipe", text: "x" } as never])
  ).rejects.toThrow(/swipe/);
});
