import { describe, expect, it } from "vitest";
import { Genres, videoId } from "../../browser-extension/genres.js";

const watch = "https://www.youtube.com/watch?v=jNQXAC9IVRw&t=3";

describe("YouTube genres", () => {
  it("reads the video of an address", () => {
    expect(videoId(watch)).toBe("jNQXAC9IVRw");
    expect(videoId("https://youtube.com/shorts/jNQXAC9IVRw")).toBe(
      "jNQXAC9IVRw",
    );
    expect(videoId("https://example.com/watch?v=jNQXAC9IVRw")).toBeNull();
    expect(videoId("not an address")).toBeNull();
  });

  it("tags only the video the genre was reported for", () => {
    const genres = new Genres();
    genres.report("jNQXAC9IVRw", "Film & Animation");
    genres.report("abcdefghijk", "");
    expect(genres.tag({ url: watch }).genre).toBe("Film & Animation");
    expect(
      genres.tag({ url: "https://www.youtube.com/watch?v=abcdefghijk" }),
    ).not.toHaveProperty("genre");
  });
});
