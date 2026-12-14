// Package box seals secrets that have to stand in the database, so that the
// database and its backups alone do not reveal them.
package box

import (
	"crypto/aes"
	"crypto/cipher"
	"crypto/hkdf"
	"crypto/sha256"
	"errors"
)

// Box seals with AES-256-GCM.
type Box struct{ aead cipher.AEAD }

// New makes a box from the operator's secret, a long random text.
func New(secret string) (*Box, error) {
	key, err := hkdf.Key(sha256.New, []byte(secret), nil, "katalab box v1", 32)
	if err != nil {
		return nil, err
	}
	block, err := aes.NewCipher(key)
	if err != nil {
		return nil, err
	}
	aead, err := cipher.NewGCMWithRandomNonce(block)
	return &Box{aead}, err
}

// Seal hides a secret. Only the same name opens it again, so a sealed text
// cannot be moved to another row.
func (b *Box) Seal(name, secret string) []byte {
	return b.aead.Seal(nil, nil, []byte(secret), []byte(name))
}

// Open returns the secret.
func (b *Box) Open(name string, sealed []byte) (string, error) {
	plain, err := b.aead.Open(nil, nil, sealed, []byte(name))
	if err != nil {
		return "", errors.New("a sealed key does not open; was KATALAB_SECRET_KEY changed?")
	}
	return string(plain), nil
}
