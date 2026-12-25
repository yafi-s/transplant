// A static program without libc. Expected to carry little or no AVX-512: the control that keeps the baseline honest.
package main

import ("bufio"; "crypto/sha256"; "encoding/json"; "fmt"; "hash/crc32"; "os"; "sort")

func main() {
	w := bufio.NewWriter(os.Stdout); h := []byte("x"); buf := make([]byte, 50000)
	for i := 0; ; i++ {
		for j := range buf { buf[j] = byte(i*j) ^ h[j%len(h)] }
		c := make(chan uint32, 4); for k := 0; k < 4; k++ { go func(k int) { c <- crc32.Checksum(buf[k*1000:], crc32.IEEETable) }(k) }
		v := []int{}; for k := 0; k < 4; k++ { v = append(v, int(<-c)) }; sort.Ints(v)
		m := map[string]int{}; for k := 0; k < 200; k++ { m[fmt.Sprint("k", buf[k]%50)] += k }; s, _ := json.Marshal(m)
		t := sha256.New(); t.Write(h); t.Write(buf); t.Write(s); fmt.Fprint(t, v); h = t.Sum(nil); fmt.Fprintf(w, "%d %x\n", i, h[:8]); w.Flush()
	}
}
