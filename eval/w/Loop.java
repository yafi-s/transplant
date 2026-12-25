import java.util.*; import java.util.zip.CRC32; import java.security.MessageDigest; import java.nio.charset.StandardCharsets;
/** Loops that HotSpot compiles to vector code, plus hashing, strings and collections. */
public class Loop {
    static int[] a = new int[20000], b = new int[20000]; static double[] x = new double[8000], y = new double[8000]; static float[] f = new float[8000]; static byte[] c = new byte[30000];
    static long ints(int i) { for (int j = 0; j < a.length; j++) a[j] = (a[j] ^ b[j]) * 31 + (j << 3) + i; long s = 0; for (int j = 0; j < a.length; j++) s += a[j]; for (int j = 0; j < a.length; j++) b[j] = Math.max(a[j] >> 5, b[j]) ^ i; return s; }
    static double dbl(int i) { for (int j = 0; j < x.length; j++) x[j] = x[j] * 0.75 + y[j] * 0.5 + i % 7; for (int j = 0; j < x.length; j++) y[j] = Math.sqrt(Math.abs(x[j])) - 1; for (int j = 0; j < f.length; j++) f[j] = (float) x[j] * 1.5f; double s = 0; for (double v : x) s += v; return s + f[i % f.length]; }
    public static void main(String[] z) throws Exception {
        MessageDigest m = MessageDigest.getInstance("SHA-256"); CRC32 crc = new CRC32(); String h = ""; for (int j = 0; j < y.length; j++) y[j] = j * 0.001;
        for (int i = 0; ; i++) {
            long s = ints(i); double d = dbl(i); for (int j = 0; j < c.length; j++) c[j] = (byte) (a[j % a.length] + j); crc.update(c); Map<String, Integer> t = new HashMap<>(); for (int j = 0; j < 200; j++) t.merge("w" + (a[j] & 63), 1, Integer::sum);
            StringBuilder o = new StringBuilder(); for (String k : new TreeSet<>(t.keySet())) o.append(k).append(t.get(k)); int[] q = Arrays.copyOf(a, 3000); Arrays.sort(q);
            h = HexFormat.of().formatHex(m.digest((h + s + Double.doubleToRawLongBits(d) + crc.getValue() + o + q[1500] + Arrays.hashCode(c)).getBytes(StandardCharsets.UTF_8))).substring(0, 16); System.out.println(i + " " + h); System.out.flush();
        }
    }
}
