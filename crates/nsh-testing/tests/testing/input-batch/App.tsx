import { type InputRef, mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { Input } from "nsh/base";

// Two plain fields. The first moves the focus to the second the moment its
// value is non-empty: a batch typed ahead of the app lands wholly in the
// first, because the focus move cannot run before the batch settles.
function App() {
  const first = signal("");
  const second = signal("");
  const focused = signal("none");
  let secondRef: InputRef | undefined;
  return (
    <View style={{ flex: 1, padding: 16, gap: 8 }}>
      <Input
        testID="first"
        value={first()}
        onFocus={() => focused.set("first")}
        onChange={(e) => {
          first.set(e.value);
          if (e.value !== "") {
            secondRef?.focus();
          }
        }}
      />
      <Input
        testID="second"
        ref={(r) => (secondRef = r)}
        value={second()}
        onFocus={() => focused.set("second")}
        onChange={(e) => second.set(e.value)}
      />
      <Text>{`first=${first()} second=${second()} focused=${focused()}`}</Text>
    </View>
  );
}

mount(() => <Window id="main">{App}</Window>);
