// A secure input typed through the macOS test driver. `SecureType.test.tsx`
// runs it in a real window.
import { mount, signal, Text, View } from "nsh";
import { Input } from "nsh/base";
import { Window } from "nsh/desktop";

function App() {
  const value = signal("");
  const focused = signal(false);
  const presses = signal(0);
  return (
    <View style={{ flex: 1, padding: 16, gap: 8, backgroundColor: "white" }}>
      <Input
        testID="secure-pin"
        masked
        value={value()}
        accessibilityLabel="PIN"
        style={{ width: 160 }}
        onFocus={() => focused.set(true)}
        onPress={() => presses.set(presses() + 1)}
        onChange={(e) => value.set(e.value)}
      />
      <Text>{`Length: ${value().length}`}</Text>
      <Text>{`Focus: ${focused() ? "yes" : "no"}`}</Text>
      <Text>{`Presses: ${presses()}`}</Text>
    </View>
  );
}

mount(() => <Window id="main">{App}</Window>);
