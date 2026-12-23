package dev.horizonlab.horizon;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import java.util.zip.ZipEntry;
import java.util.zip.ZipFile;

/**
 * What a mod file is, read from the package itself and not from its name, and whether this phone
 * can run it. No Android classes here: tests/run_mod_file_tests.py runs it on a computer.
 */
final class ModFile {
    enum Kind {
        /** Blocks, items, textures and data, no code. */
        CONTENT,
        /** Rust built to WebAssembly: runs in the game's sandbox on every phone. */
        WASM,
        /** A .hnmod with a library for this phone. */
        LIBRARY,
        /** Rust source for the PC launcher to build: nothing here can run it. */
        SOURCE
    }

    static final String LIST = "horizon-mods.txt";
    private static final int MAX_MANIFEST = 1 << 20;
    private static final Pattern TABLE = Pattern.compile("^\\[\\[?\\s*([^\\[\\]]+?)\\s*]]?\\s*(#.*)?$");
    private static final Pattern PAIR = Pattern.compile("^([A-Za-z0-9_.\"'-]+)\\s*=\\s*(.*)$");
    private static final Pattern OPTIONAL = Pattern.compile("\\boptional\\s*=\\s*true\\b");
    private static final Pattern JSON_ID = Pattern.compile("\"id\"\\s*:\\s*\"([^\"]+)\"");

    String id = "";
    String name = "";
    Kind kind = Kind.CONTENT;
    /** The mods it can't start without. */
    final Set<String> needs = new LinkedHashSet<>();

    private ModFile() {}

    /** Reads `file`; `target` is the phone's Rust target ({@link #target}). Null: not a mod. */
    static ModFile read(File file, String target) throws IOException {
        try (ZipFile zip = new ZipFile(file)) {
            ModFile mod = new ModFile();
            ZipEntry manifest = zip.getEntry("horizon-mod.toml");
            ZipEntry bundle = zip.getEntry("horizon-native.json");
            if (manifest == null && bundle == null) return null;
            if (manifest != null) mod.parse(text(zip, manifest));
            if (bundle != null) {
                // The .hnmod's own id is the one its switch goes by.
                Matcher id = JSON_ID.matcher(text(zip, bundle));
                if (id.find()) mod.id = id.group(1);
                mod.kind = hasLibrary(zip, target) ? Kind.LIBRARY : Kind.SOURCE;
            }
            if (mod.name.isEmpty()) mod.name = mod.id;
            return mod;
        }
    }

    /** The Rust target of an Android ABI, as a .hnmod names its libraries' folders. */
    static String target(String abi) {
        switch (abi) {
            case "arm64-v8a": return "aarch64-linux-android";
            case "x86_64": return "x86_64-linux-android";
            // The game opens libraries on 64-bit only (horizon_native_abi::host::target).
            default: return "";
        }
    }

    boolean runs() {
        return kind != Kind.SOURCE;
    }

    /** The folder the game reads this kind from. */
    String folder() {
        return kind == Kind.LIBRARY ? "mods" : "horizon-mods";
    }

    /** `name` with the extension the game looks for in {@link #folder}: it skips a .zip. */
    String fileName(String name) {
        String wanted = kind == Kind.LIBRARY ? ".hnmod" : ".hmod";
        String lower = name.toLowerCase(Locale.ROOT);
        if (lower.endsWith(wanted)) return name;
        for (String other : new String[] {".hnmod", ".hmod", ".zip"}) {
            if (!lower.endsWith(other)) continue;
            name = name.substring(0, name.length() - other.length());
            return name.toLowerCase(Locale.ROOT).endsWith(wanted) ? name : name + wanted;
        }
        return name + wanted;
    }

    /** The files with this mod's id in the folder it goes to. */
    List<File> copies(File home) {
        List<File> out = new ArrayList<>();
        File[] files = new File(home, folder()).listFiles();
        if (files == null) return out;
        String extension = kind == Kind.LIBRARY ? ".hnmod" : ".hmod";
        for (File f : files) {
            if (!f.isFile() || !f.getName().toLowerCase(Locale.ROOT).endsWith(extension)) continue;
            try {
                ModFile other = read(f, "");
                if (other != null && other.id.equals(id)) out.add(f);
            } catch (IOException ignored) {
                // Not this mod: the game can't read it either.
            }
        }
        return out;
    }

    /** The mods it needs that are not both installed and switched on in the game folder. */
    List<String> missing(File home) {
        Map<String, String> on = switches(home);
        List<String> out = new ArrayList<>();
        for (String need : needs) {
            if (!"true".equals(on.get(need)) || !installed(home, need)) out.add(need);
        }
        return out;
    }

    private static boolean installed(File home, String id) {
        for (String folder : new String[] {"horizon-mods", "horizon-native-mods"}) {
            File[] files = new File(home, folder).listFiles();
            if (files == null) continue;
            for (File f : files) {
                if (!f.isFile() || !f.getName().toLowerCase(Locale.ROOT).endsWith(".hmod")) continue;
                try {
                    ModFile other = read(f, "");
                    if (other != null && other.runs() && other.id.equals(id)) return true;
                } catch (IOException ignored) {
                    // A file the game can't read either.
                }
            }
        }
        return false;
    }

    /** `horizon-mods.txt` as id to "true" or "false". */
    static Map<String, String> switches(File home) {
        Map<String, String> out = new LinkedHashMap<>();
        for (String line : lines(new File(home, LIST))) {
            int colon = line.indexOf(':');
            if (colon <= 0) continue;
            String key = line.substring(0, colon).trim();
            if (key.startsWith("mod.")) out.put(key.substring(4), line.substring(colon + 1).trim());
        }
        return out;
    }

    /** Turns a mod on or off in `horizon-mods.txt`; its other lines stay. */
    static void setSwitch(File home, String id, boolean on) throws IOException {
        if (id.isEmpty()) return;
        String key = "mod." + id + ":";
        StringBuilder text = new StringBuilder();
        boolean found = false;
        for (String line : lines(new File(home, LIST))) {
            if (line.trim().isEmpty()) continue;
            if (line.startsWith(key)) {
                if (found) continue;
                found = true;
                line = key + on;
            }
            text.append(line).append('\n');
        }
        if (!found) text.append(key).append(on).append('\n');
        File list = new File(home, LIST);
        File part = new File(home, LIST + ".part");
        try (FileOutputStream out = new FileOutputStream(part)) {
            out.write(text.toString().getBytes(StandardCharsets.UTF_8));
        }
        if (!part.renameTo(list) && !(list.delete() && part.renameTo(list))) {
            throw new IOException("could not write " + LIST);
        }
    }

    private static String[] lines(File file) {
        if (!file.isFile()) return new String[0];
        try (InputStream in = new FileInputStream(file)) {
            return text(in).split("\r?\n");
        } catch (IOException e) {
            return new String[0];
        }
    }

    private void parse(String toml) {
        String table = "";
        String dependency = "";
        for (String raw : toml.split("\r?\n")) {
            String line = raw.trim();
            Matcher header = TABLE.matcher(line);
            if (header.matches()) {
                table = header.group(1).replaceAll("[\\s\"']", "");
                dependency = "";
                if (table.equals("wasm")) kind = Kind.WASM;
                else if (table.equals("native") || table.startsWith("native.")) kind = Kind.SOURCE;
                else if (table.startsWith("dependencies.")) {
                    dependency = table.substring("dependencies.".length());
                    needs.add(dependency);
                }
                continue;
            }
            Matcher pair = PAIR.matcher(line);
            if (!pair.matches()) continue;
            String key = pair.group(1).replaceAll("[\"']", "");
            String value = pair.group(2);
            if (table.isEmpty() && key.equals("id")) id = string(value);
            else if (table.isEmpty() && key.equals("name")) name = string(value);
            else if (table.equals("dependencies") && !OPTIONAL.matcher(value).find()) needs.add(key);
            else if (!dependency.isEmpty() && key.equals("optional") && value.startsWith("true")) needs.remove(dependency);
        }
    }

    /** A TOML string in either kind of quotes. */
    static String string(String value) {
        value = value.trim();
        if (value.isEmpty()) return "";
        char quote = value.charAt(0);
        if (quote != '"' && quote != '\'') return value;
        int end = value.indexOf(quote, 1);
        return end > 0 ? value.substring(1, end) : "";
    }

    private static boolean hasLibrary(ZipFile zip, String target) {
        if (target.isEmpty()) return false;
        java.util.Enumeration<? extends ZipEntry> entries = zip.entries();
        while (entries.hasMoreElements()) {
            ZipEntry e = entries.nextElement();
            if (!e.isDirectory() && e.getName().startsWith("bin/" + target + "/")) return true;
        }
        return false;
    }

    private static String text(ZipFile zip, ZipEntry e) throws IOException {
        try (InputStream in = zip.getInputStream(e)) {
            return text(in);
        }
    }

    private static String text(InputStream in) throws IOException {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        byte[] buf = new byte[8192];
        for (int n; (n = in.read(buf)) > 0; ) {
            out.write(buf, 0, n);
            if (out.size() > MAX_MANIFEST) throw new IOException("manifest too big");
        }
        return new String(out.toByteArray(), StandardCharsets.UTF_8);
    }
}
