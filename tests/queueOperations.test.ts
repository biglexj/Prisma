import {
  moveItemKeepingCurrent,
  removeItemFromQueue,
  rewindQueue,
  resolveRestoredItemIndex,
  shuffleQueueKeepingCurrentFirst,
} from "../src/features/playback/model/queueOperations";
import type { MusicQueueItem } from "../src/features/playback/model/queue";

const sampleItems: MusicQueueItem[] = [
  { id: "1", path: "D:/music/1.mp3", title: "Song 1" },
  { id: "2", path: "D:/music/2.mp3", title: "Song 2" },
  { id: "3", path: "D:/music/3.mp3", title: "Song 3" },
  { id: "4", path: "D:/music/4.mp3", title: "Song 4" },
];

function assert(condition: boolean, message: string) {
  if (!condition) throw new Error(`Assertion failed: ${message}`);
}

console.log("Testing Queue Operations...");

// 1. Move item keeping current
// Moving item from index 0 to index 3 while current is index 2 -> current should become 1
const res1 = moveItemKeepingCurrent(sampleItems, 2, 0, 3);
assert(res1.items[3].id === "1", "Item 1 moved to index 3");
assert(res1.currentIndex === 1, "CurrentIndex updated from 2 to 1");

// Moving current item (index 2) to index 0 -> current should become 0
const res2 = moveItemKeepingCurrent(sampleItems, 2, 2, 0);
assert(res2.currentIndex === 0, "Current index moved along with track");
assert(res2.items[0].id === "3", "Track 3 is now at index 0");

// 2. Remove item
// Removing item before current (remove index 1 while current is 2) -> current becomes 1
const rem1 = removeItemFromQueue(sampleItems, 2, 1);
assert(rem1.items.length === 3, "Item removed");
assert(rem1.currentIndex === 1, "Current index shifted down by 1");
assert(rem1.items[rem1.currentIndex].id === "3", "Pointer still points to track 3");

// 3. Rewind queue
const rew = rewindQueue(sampleItems, 2);
assert(rew[0].id === "3", "Track 3 is now at head");
assert(rew[1].id === "4", "Track 4 followed track 3");
assert(rew[2].id === "1", "Track 1 wrapped around");

// 4. Shuffle keeping current first
const shuf = shuffleQueueKeepingCurrentFirst(sampleItems, 2);
assert(shuf[0].id === "3", "Current item is kept at position 0");
assert(shuf.length === 4, "Total items preserved");

// 5. Restore by path
const restored = resolveRestoredItemIndex({ id: "q1", name: "Q", items: sampleItems, currentIndex: 0 }, "D:/music/3.mp3", 0);
assert(restored === 2, "Resolved correctly to index 2");

console.log("All Queue Operations Tests PASSED 100%!");
