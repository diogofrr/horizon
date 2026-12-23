package dev.horizonlab.horizon;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.RandomAccessFile;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Collections;
import java.util.Comparator;
import java.util.List;
import java.util.zip.GZIPInputStream;

/** What the launcher's Logs tab shows: the files the game and its download write, and logcat. */
final class LogFiles {
    /** The most of a log's end the page gets. */
    static final int TAIL = 256 << 10;
    private static final int OLD = 15;
    /** The most an archive may unpack to before its reading stops. */
    private static final long UNPACKED = 64L << 20;

    /** {@code kind}: game, setup, crash, system, report or old. */
    static final class Entry {
        final String id;
        final String kind;
        final File file;

        Entry(String id, String kind, File file) {
            this.id = id;
            this.kind = kind;
            this.file = file;
        }
    }

    private LogFiles() {}

    /** @param home the game's folder, @param data where the download works, @param internal the app's own */
    static List<Entry> list(File home, File data, File internal) {
        List<Entry> out = new ArrayList<>();
        add(out, "game", new File(home, "logs/latest.log"));
        add(out, "setup", new File(data, "logs/setup.log"));
        add(out, "crash", new File(internal, "crash-last.txt"));
        out.add(new Entry("system", "system", null));
        newest(out, "report", new File(home, "crash-reports"), ".txt");
        newest(out, "old", new File(home, "logs"), ".log.gz");
        return out;
    }

    private static void add(List<Entry> out, String kind, File file) {
        if (file.isFile()) out.add(new Entry(kind + "/" + file.getName(), kind, file));
    }

    private static void newest(List<Entry> out, String kind, File dir, String suffix) {
        File[] all = dir.listFiles();
        if (all == null) return;
        // The times are read once: a sort must not see one change.
        List<Object[]> dated = new ArrayList<>();
        for (File f : all) if (f.getName().endsWith(suffix)) dated.add(new Object[] {f, f.lastModified()});
        Collections.sort(dated, new Comparator<Object[]>() {
            public int compare(Object[] x, Object[] y) {
                return Long.compare((Long) y[1], (Long) x[1]);
            }
        });
        for (int i = 0; i < Math.min(OLD, dated.size()); i++) add(out, kind, (File) dated.get(i)[0]);
    }

    /** The entry the page names; only a listed one, so no path comes from the page. */
    static Entry find(List<Entry> entries, String id) {
        for (Entry e : entries) if (e.id.equals(id)) return e;
        return null;
    }

    /** The last {@link #TAIL} bytes of the log, from a line's start. */
    static String read(Entry e) throws IOException {
        if (e.file == null) return system();
        if (e.file.getName().endsWith(".gz")) {
            try (InputStream in = new GZIPInputStream(new FileInputStream(e.file))) {
                return end(in);
            }
        }
        try (RandomAccessFile in = new RandomAccessFile(e.file, "r")) {
            long from = Math.max(0, in.length() - TAIL);
            in.seek(from);
            byte[] bytes = new byte[(int) (in.length() - from)];
            int have = 0, n;
            while (have < bytes.length && (n = in.read(bytes, have, bytes.length - have)) > 0) have += n;
            return text(bytes, have, from > 0);
        }
    }

    /** This app's own lines of Android's log: no permission needed, and no other app's are in it. */
    private static String system() throws IOException {
        Process p = new ProcessBuilder("logcat", "-d", "-v", "threadtime", "-t", "2000").redirectErrorStream(true).start();
        p.getOutputStream().close();
        try (InputStream in = p.getInputStream()) {
            return end(in);
        } finally {
            p.destroy();
        }
    }

    private static String end(InputStream in) throws IOException {
        byte[] buf = new byte[1 << 15];
        byte[] last = new byte[0];
        ByteArrayOutputStream now = new ByteArrayOutputStream();
        boolean cut = false;
        long total = 0;
        int n;
        while (total < UNPACKED && (n = in.read(buf)) > 0) {
            total += n;
            now.write(buf, 0, n);
            if (now.size() >= TAIL) {
                cut |= last.length > 0;
                last = now.toByteArray();
                now.reset();
            }
        }
        byte[] all = new byte[last.length + now.size()];
        System.arraycopy(last, 0, all, 0, last.length);
        System.arraycopy(now.toByteArray(), 0, all, last.length, now.size());
        int from = Math.max(0, all.length - TAIL);
        byte[] kept = java.util.Arrays.copyOfRange(all, from, all.length);
        return text(kept, kept.length, cut || from > 0);
    }

    private static String text(byte[] bytes, int length, boolean cut) {
        int from = 0;
        if (cut) {
            while (from < length && bytes[from] != '\n') from++;
            from = from < length ? from + 1 : 0;
        }
        return new String(bytes, from, length - from, StandardCharsets.UTF_8);
    }
}
