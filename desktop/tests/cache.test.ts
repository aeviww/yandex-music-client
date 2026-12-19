import { expect, test } from "bun:test";
import { readCache, setCacheAccount, swr, writeCache } from "../src/lib/cache";

test("a late response cannot overwrite the next account's library", async () => {
  const key = "test-library";
  const updates: string[] = [];
  try {
    setCacheAccount(1);
    writeCache(key, "first");
    const pending = swr(key, async () => "late", {
      onData: (data) => updates.push(data),
    });
    setCacheAccount(2);
    expect(readCache(key)).toBeNull();
    writeCache(key, "second");
    await pending;
    expect(updates).toEqual(["first"]);
    expect(readCache(key)).toBe("second");
  } finally {
    setCacheAccount(null);
  }
});
