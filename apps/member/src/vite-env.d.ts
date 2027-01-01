/// <reference types="vite/client" />

declare module 'qrcode-generator' {
  interface QrCodeInstance {
    addData(data: string): void;
    make(): void;
    createSvgTag(cellSize?: number, margin?: number, alt?: string, title?: string): string;
  }
  const qrcode: (typeNumber: number, errorCorrectionLevel: string) => QrCodeInstance;
  export default qrcode;
}
