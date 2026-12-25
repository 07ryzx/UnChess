import { getStore } from "@netlify/blobs";

const STORE_NAME = "unchess-forum";
const INDEX_KEY = "threads_index";
const VALID_CATS = new Set(["Help", "Bug Report", "Suggestion", "Mods", "Themes"]);

function json(data, status = 200) {
  return new Response(JSON.stringify(data), {
    status,
    headers: {
      "Content-Type": "application/json",
      "Cache-Control": "no-store",
      "Access-Control-Allow-Origin": "*",
      "Access-Control-Allow-Methods": "GET, POST, OPTIONS",
      "Access-Control-Allow-Headers": "Content-Type",
    },
  });
}

function clean(s, maxLen = 2000) {
  return String(s || "").trim().slice(0, maxLen);
}

export default async (req) => {
  if (req.method === "OPTIONS") return json({}, 204);

  let store;
  try {
    store = getStore(STORE_NAME);
  } catch (e) {
    return json({ error: "Blobs store unavailable", detail: String(e) }, 500);
  }

  const url = new URL(req.url);
  const action = url.searchParams.get("action") || "";
  const id = url.searchParams.get("id") || "";

  if (req.method === "GET") {
    if (id) {
      const thread = await store.get(`thread_${id}`, { type: "json" });
      if (!thread) return json({ error: "Thread not found" }, 404);
      return json({ thread });
    }
    const index = (await store.get(INDEX_KEY, { type: "json" })) || [];
    const cat = url.searchParams.get("category") || "All";
    const sort = url.searchParams.get("sort") || "newest";
    let list = Array.isArray(index) ? [...index] : [];
    if (cat !== "All") {
      list = list.filter((t) => (t.category || "").toLowerCase() === cat.toLowerCase());
    }
    list.sort((a, b) => {
      if (sort === "popular") return (b.likes || 0) - (a.likes || 0);
      if (sort === "discussed") return (b.replyCount || 0) - (a.replyCount || 0);
      return (b.updatedAt || b.createdAt || "").localeCompare(a.updatedAt || a.createdAt || "");
    });
    return json({ threads: list, syncedAt: new Date().toISOString() });
  }

  if (req.method === "POST") {
    let payload = {};
    try {
      payload = await req.json();
    } catch (_) {
      return json({ error: "Invalid JSON body" }, 400);
    }

    if (action === "reply") {
      const tid = clean(payload.threadId, 64);
      const body = clean(payload.body, 3000);
      const author = clean(payload.author || "Anonymous", 40) || "Anonymous";
      if (!tid || !body) return json({ error: "threadId and body are required" }, 400);
      const thread = await store.get(`thread_${tid}`, { type: "json" });
      if (!thread) return json({ error: "Thread not found" }, 404);
      const reply = {
        id: `r_${Date.now()}_${Math.random().toString(36).slice(2, 7)}`,
        author,
        body,
        createdAt: new Date().toISOString(),
      };
      thread.replies = Array.isArray(thread.replies) ? [...thread.replies, reply] : [reply];
      thread.replyCount = thread.replies.length;
      thread.updatedAt = reply.createdAt;
      await store.setJSON(`thread_${tid}`, thread);

      const index = (await store.get(INDEX_KEY, { type: "json" })) || [];
      const row = index.find((x) => x.id === tid);
      if (row) {
        row.replyCount = thread.replyCount;
        row.updatedAt = thread.updatedAt;
        await store.setJSON(INDEX_KEY, index);
      }
      return json({ thread, reply }, 201);
    }

    if (action === "like") {
      const tid = clean(payload.threadId, 64);
      if (!tid) return json({ error: "threadId is required" }, 400);
      const thread = await store.get(`thread_${tid}`, { type: "json" });
      if (!thread) return json({ error: "Thread not found" }, 404);
      thread.likes = (thread.likes || 0) + 1;
      await store.setJSON(`thread_${tid}`, thread);

      const index = (await store.get(INDEX_KEY, { type: "json" })) || [];
      const row = index.find((x) => x.id === tid);
      if (row) {
        row.likes = thread.likes;
        await store.setJSON(INDEX_KEY, index);
      }
      return json({ likes: thread.likes });
    }

    // Default POST: create new thread
    const title = clean(payload.title, 120);
    const body = clean(payload.body, 4000);
    const author = clean(payload.author || "Anonymous", 40) || "Anonymous";
    const category = VALID_CATS.has(payload.category) ? payload.category : "Help";
    if (!title || !body) return json({ error: "Title and body are required" }, 400);

    const tid = `${Date.now()}_${Math.random().toString(36).slice(2, 7)}`;
    const now = new Date().toISOString();
    const thread = {
      id: tid,
      title,
      body,
      author,
      category,
      likes: 0,
      replyCount: 0,
      replies: [],
      createdAt: now,
      updatedAt: now,
    };
    await store.setJSON(`thread_${tid}`, thread);

    const index = (await store.get(INDEX_KEY, { type: "json" })) || [];
    index.unshift({
      id: tid,
      title,
      category,
      author,
      likes: 0,
      replyCount: 0,
      createdAt: now,
      updatedAt: now,
    });
    await store.setJSON(INDEX_KEY, index.slice(0, 500));
    return json({ thread }, 201);
  }

  return json({ error: "Method not allowed" }, 405);
};
