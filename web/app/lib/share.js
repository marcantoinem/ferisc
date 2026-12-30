// A link that opens the page as it is: the edited example, compressed into
// the part of the address after '#'. `#example=uart` opens an example as
// it ships. No DOM: tested in Node.

const fromBase64url = (text) => Uint8Array.from(atob(text.replace(/-/g, "+").replace(/_/g, "/")), (c) => c.charCodeAt(0));

async function through(stream, bytes) {
  const out = new Response(new Blob([bytes]).stream().pipeThrough(stream));
  return new Uint8Array(await out.arrayBuffer());
}

/** The state as the text after `#s=`. */
export async function encodeState(state) {
  const bytes = await through(new CompressionStream("deflate-raw"), new TextEncoder().encode(JSON.stringify(state)));
  let text = "";
  for (let i = 0; i < bytes.length; i += 4096) text += String.fromCharCode(...bytes.subarray(i, i + 4096));
  return btoa(text).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}

/**
 * What a link's '#' part asks for: {state}, {example, try}, or null.
 * `#example=ws2812&try=0` opens an example and does its first experiment.
 */
export async function readLink(hash) {
  const params = new URLSearchParams(hash.replace(/^#/, ""));
  if (params.get("s")) {
    try {
      const json = await through(new DecompressionStream("deflate-raw"), fromBase64url(params.get("s")));
      const state = JSON.parse(new TextDecoder().decode(json));
      return state && typeof state.example === "string" && Array.isArray(state.sms) ? { state } : null;
    } catch {
      return null;
    }
  }
  if (params.get("example")) {
    const n = params.get("try");
    return { example: params.get("example"), try: n !== null && /^\d+$/.test(n) ? +n : null };
  }
  return null;
}
