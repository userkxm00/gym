// Gym pairing code: a QR (or pasteable string) that carries a gym's Supabase
// URL + anon key, so members can link the app to THEIR gym with one scan —
// no per-gym APK build and no manual typing of long keys.
//
// The owner shows the code from Settings (in a build pre-configured with the
// gym's secrets) and displays/prints the QR at reception. Members scan it
// once from the gate's Settings sheet; the values land in the same
// device-local config the manual Settings fields use.
//
// Format: GYMFLOW1:<base64url(JSON {u,k})>. Raw JSON is also accepted when
// pasting. The anon key is public by design (RLS protects the data).

export interface PairingPayload {
  url: string;
  anonKey: string;
}

const PREFIX = 'GYMFLOW1:';

function b64urlEncode(text: string): string {
  const bytes = new TextEncoder().encode(text);
  let bin = '';
  bytes.forEach((b) => {
    bin += String.fromCharCode(b);
  });
  return btoa(bin).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

function b64urlDecode(data: string): string {
  const b64 = data.replace(/-/g, '+').replace(/_/g, '/');
  const pad = data.length % 4 === 0 ? '' : '='.repeat(4 - (data.length % 4));
  const bin = atob(b64 + pad);
  const bytes = Uint8Array.from(bin, (c) => c.charCodeAt(0));
  return new TextDecoder().decode(bytes);
}

export function encodePairing(url: string, anonKey: string): string {
  return PREFIX + b64urlEncode(JSON.stringify({ u: url, k: anonKey }));
}

export function decodePairing(raw: string): PairingPayload | null {
  const text = raw.trim();
  if (!text) return null;
  try {
    const jsonStr = text.startsWith(PREFIX) ? b64urlDecode(text.slice(PREFIX.length)) : text;
    const obj = JSON.parse(jsonStr) as Record<string, unknown>;
    const url = (obj.u ?? obj.url) as string | undefined;
    const anonKey = (obj.k ?? obj.anonKey) as string | undefined;
    if (
      typeof url === 'string' &&
      typeof anonKey === 'string' &&
      url.startsWith('http') &&
      anonKey.length > 20
    ) {
      return { url, anonKey };
    }
  } catch {
    /* not a pairing code */
  }
  return null;
}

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
    const payload = text ? decodePairing(text) : null;
    return payload ? { status: 'ok', payload } : { status: 'fail' };
  } catch (e) {
    const msg = e instanceof Error ? e.message.toLowerCase() : '';
    if (msg.includes('cancel')) return { status: 'cancelled' };
    return { status: 'fail' };
  }
}
