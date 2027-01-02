// Gym pairing code: a QR (or pasteable string) that links the app to a gym's
// Supabase project with one scan — no per-gym APK build, no manual typing.
//
// Two formats:
//  - GYMFLOW2: (current) AES-256-GCM encrypted JSON {u,k,n,p,w,f,i,m}
//    (url, anonKey, gymName, phone, whatsapp, facebook, instagram, maps).
//    The key is SHA-256 of PAIRING_SECRET below — the same constant the
//    desktop app uses to encrypt. A photo of a printed QR therefore shows
//    only ciphertext to casual readers/other apps; only GymFlow (which
//    embeds the secret) can read it. Honest limit: the secret ships inside
//    both apps, so this is sturdy obfuscation, not absolute secrecy — the
//    real protection remains Supabase RLS (the anon key is public by design
//    and already inside every APK).
//  - GYMFLOW1: (legacy) plain base64url JSON {u,k} — still accepted so QRs
//    printed before v2 keep working.
//
// The owner shows the code from Settings (desktop app or this app) and
// displays/prints the QR at reception. Members scan it once from the gate's
// Settings sheet; the values land in the same device-local config the
// manual Settings fields use.

export interface PairingPayload {
  url: string;
  anonKey: string;
  gymName?: string;
  phone?: string;
  whatsapp?: string;
  facebook?: string;
  instagram?: string;
  maps?: string;
}

const PREFIX_V1 = 'GYMFLOW1:';
const PREFIX_V2 = 'GYMFLOW2:';
// MUST MATCH the desktop app (apps/desktop/src/main.rs PAIRING_SECRET).
const PAIRING_SECRET = 'gymflow-pairing-v2-secret-9f27c1';

/* ------------------------------------------------------------------ */
/* base64url helpers                                                   */
/* ------------------------------------------------------------------ */

function bytesToB64url(bytes: Uint8Array): string {
  let bin = '';
  bytes.forEach((b) => {
    bin += String.fromCharCode(b);
  });
  return btoa(bin).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

function b64urlToBytes(data: string): Uint8Array {
  const b64 = data.replace(/-/g, '+').replace(/_/g, '/');
  const pad = data.length % 4 === 0 ? '' : '='.repeat(4 - (data.length % 4));
  const bin = atob(b64 + pad);
  return Uint8Array.from(bin, (c) => c.charCodeAt(0));
}

function textToBytes(text: string): Uint8Array<ArrayBuffer> {
  const encoded = new TextEncoder().encode(text);
  const out = new Uint8Array(new ArrayBuffer(encoded.length));
  out.set(encoded);
  return out;
}

function bytesToText(bytes: Uint8Array): string {
  return new TextDecoder().decode(bytes);
}

/* ------------------------------------------------------------------ */
/* v1 — legacy plain payload                                           */
/* ------------------------------------------------------------------ */

export function encodePairing(url: string, anonKey: string): string {
  return PREFIX_V1 + bytesToB64url(textToBytes(JSON.stringify({ u: url, k: anonKey })));
}

function payloadFromObj(obj: Record<string, unknown>): PairingPayload | null {
  const url = (obj.u ?? obj.url) as string | undefined;
  const anonKey = (obj.k ?? obj.anonKey) as string | undefined;
  if (
    typeof url !== 'string' ||
    typeof anonKey !== 'string' ||
    !url.startsWith('http') ||
    anonKey.length <= 20
  ) {
    return null;
  }
  const str = (v: unknown): string | undefined =>
    typeof v === 'string' && v.trim() !== '' ? v : undefined;
  return {
    url,
    anonKey,
    gymName: str(obj.n ?? obj.gymName),
    phone: str(obj.p ?? obj.phone),
    whatsapp: str(obj.w ?? obj.whatsapp),
    facebook: str(obj.f ?? obj.facebook),
    instagram: str(obj.i ?? obj.instagram),
    maps: str(obj.m ?? obj.maps),
  };
}

export function decodePairing(raw: string): PairingPayload | null {
  const text = raw.trim();
  if (!text) return null;
  try {
    const jsonStr = text.startsWith(PREFIX_V1)
      ? bytesToText(b64urlToBytes(text.slice(PREFIX_V1.length)))
      : text;
    return payloadFromObj(JSON.parse(jsonStr) as Record<string, unknown>);
  } catch {
    return null;
  }
}

/* ------------------------------------------------------------------ */
/* v2 — AES-256-GCM encrypted payload                                  */
/* ------------------------------------------------------------------ */

let cachedKey: Promise<CryptoKey> | null = null;

function pairingKey(): Promise<CryptoKey> {
  if (!cachedKey) {
    cachedKey = (async () => {
      const digest = await crypto.subtle.digest('SHA-256', textToBytes(PAIRING_SECRET));
      return crypto.subtle.importKey('raw', digest, { name: 'AES-GCM' }, false, [
        'encrypt',
        'decrypt',
      ]);
    })();
  }
  return cachedKey;
}

export async function encryptPairing(payload: PairingPayload): Promise<string> {
  const obj: Record<string, string> = { u: payload.url, k: payload.anonKey };
  const put = (key: string, val?: string) => {
    if (val && val.trim() !== '') obj[key] = val;
  };
  put('n', payload.gymName);
  put('p', payload.phone);
  put('w', payload.whatsapp);
  put('f', payload.facebook);
  put('i', payload.instagram);
  put('m', payload.maps);
  const key = await pairingKey();
  const iv = crypto.getRandomValues(new Uint8Array(new ArrayBuffer(12)));
  const ct = new Uint8Array(
    await crypto.subtle.encrypt({ name: 'AES-GCM', iv }, key, textToBytes(JSON.stringify(obj))),
  );
  const bytes = new Uint8Array(iv.length + ct.length);
  bytes.set(iv, 0);
  bytes.set(ct, iv.length);
  return PREFIX_V2 + bytesToB64url(bytes);
}

export async function decryptPairing(raw: string): Promise<PairingPayload | null> {
  const text = raw.trim();
  if (!text.startsWith(PREFIX_V2)) return null;
  try {
    const bytes = b64urlToBytes(text.slice(PREFIX_V2.length));
    if (bytes.length <= 12 + 16) return null; // need iv + at least the GCM tag
    const iv = bytes.slice(0, 12) as Uint8Array<ArrayBuffer>;
    const ct = bytes.slice(12) as Uint8Array<ArrayBuffer>;
    const key = await pairingKey();
    const plain = await crypto.subtle.decrypt({ name: 'AES-GCM', iv }, key, ct);
    return payloadFromObj(JSON.parse(bytesToText(new Uint8Array(plain))) as Record<string, unknown>);
  } catch {
    return null;
  }
}

/** Decode any supported pairing code (v2 encrypted, v1 legacy, raw JSON). */
export async function decodePairingAny(raw: string): Promise<PairingPayload | null> {
  const text = raw.trim();
  if (text.startsWith(PREFIX_V2)) return decryptPairing(text);
  return decodePairing(text);
}

/* ------------------------------------------------------------------ */
/* camera scan                                                         */
/* ------------------------------------------------------------------ */

export type ScanResult =
  | { status: 'ok'; payload: PairingPayload }
  | { status: 'cancelled' }
  | { status: 'fail' };

async function decodeQrFromBlob(blob: Blob): Promise<string | null> {
  const { default: jsQR } = await import('jsqr');
  const bmp = await createImageBitmap(blob);
  const maxSide = 1600;
  const scale = Math.min(1, maxSide / Math.max(bmp.width, bmp.height));
  const w = Math.max(1, Math.round(bmp.width * scale));
  const h = Math.max(1, Math.round(bmp.height * scale));
  const canvas = document.createElement('canvas');
  canvas.width = w;
  canvas.height = h;
  const ctx = canvas.getContext('2d');
  if (!ctx) return null;
  ctx.drawImage(bmp, 0, 0, w, h);
  const img = ctx.getImageData(0, 0, w, h);
  const code = jsQR(img.data, w, h);
  return code ? code.data : null;
}

/** Open the camera, take one photo and try to read a gym pairing QR from it. */
export async function scanPairingQr(): Promise<ScanResult> {
  try {
    const { Camera, CameraResultType, CameraSource } = await import('@capacitor/camera');
    const photo = await Camera.getPhoto({
      source: CameraSource.Camera,
      quality: 85,
      resultType: CameraResultType.Uri,
      allowEditing: false,
    });
    if (!photo.webPath) return { status: 'fail' };
    const blob = await (await fetch(photo.webPath)).blob();
    const text = await decodeQrFromBlob(blob);
    const payload = text ? await decodePairingAny(text) : null;
    return payload ? { status: 'ok', payload } : { status: 'fail' };
  } catch (e) {
    const msg = e instanceof Error ? e.message.toLowerCase() : '';
    if (msg.includes('cancel')) return { status: 'cancelled' };
    return { status: 'fail' };
  }
}
