package party

import (
	"crypto/rand"
	"errors"
	"strings"
)

// Alphabet omits characters that are easy to misread aloud: 0, O, 1 and I.
const Alphabet = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789"

const CodeLength = 5

// Generate returns a party code.
func Generate(n int) (string, error) {
	if n <= 0 {
		return "", errors.New("party: invalid code length")
	}
	buf := make([]byte, n)
	raw := make([]byte, n)
	if _, err := rand.Read(raw); err != nil {
		return "", err
	}
	for i := range buf {
		buf[i] = Alphabet[int(raw[i])%len(Alphabet)]
	}
	return string(buf), nil
}

// ValidCode reports whether code uses the invite alphabet.
func ValidCode(code string) bool {
	if len(code) != CodeLength {
		return false
	}
	for _, r := range code {
		if !strings.ContainsRune(Alphabet, r) {
			return false
		}
	}
	return true
}

// NormalizeCode trims and uppercases an invite code.
func NormalizeCode(code string) string {
	return strings.ToUpper(strings.TrimSpace(code))
}
