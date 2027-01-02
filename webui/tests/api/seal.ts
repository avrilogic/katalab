// What KataLab keeps of idp stands sealed in its database (idp_state). A test that wants
// idp to have been silent for a day opens it, changes when idp was heard last, and
// seals it again.
import { createCipheriv, createDecipheriv, hkdfSync, randomBytes } from 'node:crypto';

const key = (secret: string) => Buffer.from(hkdfSync('sha256', secret, '', 'katalab box v1', 32));

/** Seals as KataLab does: AES-256-GCM, the nonce first; it opens under the same name only. */
export function seal(secret: string, name: string, plain: string): Buffer {
	const nonce = randomBytes(12);
	const box = createCipheriv('aes-256-gcm', key(secret), nonce).setAAD(Buffer.from(name));
	return Buffer.concat([nonce, box.update(plain), box.final(), box.getAuthTag()]);
}

export function unseal(secret: string, name: string, sealed: Buffer): string {
	const box = createDecipheriv('aes-256-gcm', key(secret), sealed.subarray(0, 12)).setAAD(Buffer.from(name)).setAuthTag(sealed.subarray(-16));
	return Buffer.concat([box.update(sealed.subarray(12, -16)), box.final()]).toString();
}
