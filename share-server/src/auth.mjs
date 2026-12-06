import { timingSafeEqual } from "node:crypto";

function sameSecret(provided, expected) {
  const left = Buffer.from(provided);
  const right = Buffer.from(expected);
  return left.length === right.length && timingSafeEqual(left, right);
}

export function isAuthorized(req, token) {
  const header = String(req.headers.authorization || "");
  const provided = header.startsWith("Bearer ")
    ? header.slice(7).trim()
    : String(req.headers["x-share-token"] || "").trim();
  return sameSecret(provided, token);
}
