package dev.horizonlab.horizon;

import java.io.File;
import java.io.FileOutputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.Arrays;
import java.util.Collections;
import java.util.zip.ZipEntry;
import java.util.zip.ZipOutputStream;

public final class ModFileTest {
    private static final String ARM = "aarch64-linux-android";
    private static File home;

    public static void main(String[] args) throws Exception {
        home = Files.createTempDirectory("home").toFile();
        kinds();
        names();
        dependencies();
        switches();
        updates();
        System.out.println("ModFile: all tests passed");
    }

    private static void kinds() throws Exception {
        String head = "id = 'carry' # single quotes\nname = \"Carry = On\"\nversion = \"1\"\n";
        ModFile wasm = mod("a.hmod", "horizon-mod.toml", head + "[wasm]\nsha512 = \"x\"\n[[jar]]\nid = \"other\"\nname = \"Other\"\n");
        same(ModFile.Kind.WASM, wasm.kind);
        same("carry", wasm.id);
        same("Carry = On", wasm.name);
        same(ModFile.Kind.CONTENT, mod("a.hmod", "horizon-mod.toml", head).kind);
        same(ModFile.Kind.SOURCE, mod("a.hmod", "horizon-mod.toml", head + "[ native ] # the launcher builds it\ngame = \"26.3\"\n").kind);
        same(ModFile.Kind.SOURCE, mod("a.hmod", "horizon-mod.toml", head + "[[native.mixin]]\nid = \"m\"\n").kind);

        String bundle = "{ \"schema\": 1, \"id\": \"laser\" }";
        ModFile library = mod("a.hnmod", "horizon-native.json", bundle, "bin/" + ARM + "/liblaser.so", "x");
        same(ModFile.Kind.LIBRARY, library.kind);
        same("laser", library.id);
        same(ModFile.Kind.SOURCE, mod("a.hnmod", "horizon-native.json", bundle).kind);
        same(ModFile.Kind.SOURCE, mod("a.hnmod", "horizon-native.json", bundle, "bin/x86_64-linux-android/liblaser.so", "x").kind);
        same(null, mod("a.zip", "pack.mcmeta", "{}"));
    }

    private static void names() throws Exception {
        ModFile wasm = mod("a.hmod", "horizon-mod.toml", "id = \"a\"\n[wasm]\n");
        same("horizon-mods", wasm.folder());
        same("a.hmod", wasm.fileName("a.zip"));
        same("a.hmod", wasm.fileName("a.hmod.zip"));
        same("a.hmod", wasm.fileName("a.hnmod"));
        same("A.HMOD", wasm.fileName("A.HMOD"));
        same("download.hmod", wasm.fileName("download"));
    }

    private static void dependencies() throws Exception {
        ModFile addon = mod("addon.hmod", "horizon-mod.toml", "id = \"addon\"\n[dependencies]\nlib = \">=1\"\n"
                + "extra = { version = \"*\", optional = true }\n[dependencies.table]\nversion = \"*\"\noptional = true\n[wasm]\n");
        same(Collections.singletonList("lib"), addon.missing(home));
        write("horizon-mods/lib.hmod", "horizon-mod.toml", "id = \"lib\"\n[wasm]\n");
        same(Collections.singletonList("lib"), addon.missing(home));
        ModFile.setSwitch(home, "lib", true);
        same(Collections.emptyList(), addon.missing(home));
    }

    private static void switches() throws Exception {
        File list = new File(home, ModFile.LIST);
        Files.write(list.toPath(), "wasm.memory_cap_mib:512\nmod.a:true\nkey.a.zoom:key.keyboard.x\n".getBytes(StandardCharsets.UTF_8));
        ModFile.setSwitch(home, "a", false);
        ModFile.setSwitch(home, "b", true);
        same(Arrays.asList("wasm.memory_cap_mib:512", "mod.a:false", "key.a.zoom:key.keyboard.x", "mod.b:true"),
                Files.readAllLines(list.toPath()));
        same("{a=false, b=true}", ModFile.switches(home).toString());
    }

    private static void updates() throws Exception {
        write("horizon-mods/zoom-1.hmod", "horizon-mod.toml", "id = \"zoom\"\n[wasm]\n");
        write("horizon-mods/zoomed.hmod", "horizon-mod.toml", "id = \"zoomed\"\n[wasm]\n");
        ModFile zoom = mod("zoom.hmod", "horizon-mod.toml", "id = \"zoom\"\n[wasm]\n");
        same(Collections.singletonList(new File(home, "horizon-mods/zoom-1.hmod")), zoom.copies(home));
    }

    private static ModFile mod(String name, String... entries) throws Exception {
        return ModFile.read(write(name, entries), ARM);
    }

    private static File write(String name, String... entries) throws Exception {
        File file = new File(home, name);
        file.getParentFile().mkdirs();
        try (ZipOutputStream zip = new ZipOutputStream(new FileOutputStream(file))) {
            for (int i = 0; i < entries.length; i += 2) {
                zip.putNextEntry(new ZipEntry(entries[i]));
                zip.write(entries[i + 1].getBytes(StandardCharsets.UTF_8));
                zip.closeEntry();
            }
        }
        return file;
    }

    private static void same(Object expected, Object actual) {
        if (expected == null ? actual != null : !expected.equals(actual)) {
            throw new AssertionError("expected " + expected + ", got " + actual);
        }
    }
}
