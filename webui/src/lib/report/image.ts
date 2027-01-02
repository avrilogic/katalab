// Screenshots of a report. Whatever comes in goes through a canvas: that makes
// it small enough for one call and leaves everything behind that is no picture,
// like the place where a photo was taken.

/** The limit of the service (`MAX_SCREENSHOT` in backend/crates/core/src/report). */
export const maxBytes = 600 * 1024;
const maxSide = 1920;

const asJpeg = (canvas: HTMLCanvasElement, quality: number) =>
	new Promise<Blob | null>((done) => canvas.toBlob(done, 'image/jpeg', quality));

/** A JPEG below the limit. Fails if the file is no image. */
export async function shrink(image: Blob): Promise<Blob> {
	const bitmap = await createImageBitmap(image);
	try {
		let scale = Math.min(1, maxSide / Math.max(bitmap.width, bitmap.height));
		for (let i = 0; i < 6; i++, scale *= 0.7) {
			const canvas = document.createElement('canvas');
			canvas.width = Math.max(1, Math.round(bitmap.width * scale));
			canvas.height = Math.max(1, Math.round(bitmap.height * scale));
			const c = canvas.getContext('2d')!;
			// JPEG has no transparency; it would turn black.
			c.fillStyle = '#fff';
			c.fillRect(0, 0, canvas.width, canvas.height);
			c.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
			for (const quality of [0.85, 0.65]) {
				const blob = await asJpeg(canvas, quality);
				if (blob && blob.size <= maxBytes) return blob;
			}
		}
	} finally {
		bitmap.close();
	}
	throw new Error('the image cannot be made small enough');
}

/** Phones cannot take a picture of a page. */
export const canCapture = () => !!navigator.mediaDevices?.getDisplayMedia;

/** One picture of the tab or window the person picks; undefined if they would rather not. */
export async function capture(): Promise<Blob | undefined> {
	let stream: MediaStream;
	try {
		stream = await navigator.mediaDevices.getDisplayMedia({
			video: { displaySurface: 'browser' },
			audio: false,
			// Chrome: offer this tab first, and allow it at all.
			preferCurrentTab: true,
			selfBrowserSurface: 'include'
		} as DisplayMediaStreamOptions);
	} catch (err) {
		if (err instanceof Error && (err.name === 'NotAllowedError' || err.name === 'AbortError')) return undefined;
		throw err;
	}
	try {
		const video = document.createElement('video');
		video.srcObject = stream;
		video.muted = true;
		await video.play();
		// The bar that says "sharing" moves the page first.
		await new Promise((done) => setTimeout(done, 300));
		const canvas = document.createElement('canvas');
		canvas.width = video.videoWidth;
		canvas.height = video.videoHeight;
		canvas.getContext('2d')!.drawImage(video, 0, 0);
		const blob = await new Promise<Blob | null>((done) => canvas.toBlob(done));
		if (!blob) throw new Error('no picture');
		return blob;
	} finally {
		for (const t of stream.getTracks()) t.stop();
	}
}
