package party

import "testing"

func TestValidCode(t *testing.T) {
	cases := []struct {
		code string
		ok   bool
	}{
		{"X7K92", true},
		{"x7k92", false},
		{"O0I11", false},
		{"AB", false},
	}
	for _, tc := range cases {
		if got := ValidCode(tc.code); got != tc.ok {
			t.Fatalf("%q: want %v got %v", tc.code, tc.ok, got)
		}
	}
}

func TestNormalizeCode(t *testing.T) {
	if got := NormalizeCode(" x7k92 "); got != "X7K92" {
		t.Fatalf("got %q", got)
	}
}