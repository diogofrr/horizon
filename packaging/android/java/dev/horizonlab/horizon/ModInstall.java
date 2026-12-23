package dev.horizonlab.horizon;

import android.os.Build;
import java.io.File;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.StandardCopyOption;
import java.util.List;

/** Installs a mod file; both the launcher's Install button and "open with Horizon" end here. */
final class ModInstall {
    private ModInstall() {}

    /**
     * Puts `staged` (picked as `name`) where the game reads its kind from and turns it on. Returns
     * what to tell the player; an exception's message is for the player too.
     */
    static String install(File staged, String name, File home) throws Exception {
        ModFile mod;
        try {
            mod = ModFile.read(staged, target());
        } catch (IOException e) {
            throw new Exception(Ui.t("Файл мода повреждён: ", "The mod file is damaged: ") + name);
        }
        if (mod == null || mod.id.isEmpty()) {
            throw new Exception(Ui.t("Это не мод Horizon: ", "This is not a Horizon mod: ") + name);
        }
        if (!mod.runs()) throw new Exception(sourceOnly(mod.name));

        File dir = new File(home, mod.folder());
        if (!dir.isDirectory() && !dir.mkdirs()) {
            throw new Exception(Ui.t("Не удалось создать папку ", "Could not create the folder ") + dir.getName());
        }
        String fileName = mod.fileName(name);
        File part = new File(dir, fileName + ".part");
        try {
            Files.copy(staged.toPath(), part.toPath(), StandardCopyOption.REPLACE_EXISTING);
            Files.move(part.toPath(), new File(dir, fileName).toPath(), StandardCopyOption.REPLACE_EXISTING);
        } finally {
            part.delete();
        }
        // An update under another file name: of two files with one id the game takes the first by name.
        for (File old : mod.copies(home)) {
            if (!old.getName().equals(fileName)) old.delete();
        }

        List<String> missing = mod.missing(home);
        if (!missing.isEmpty()) {
            // On without them, the game refuses to start at all.
            return mod.name + ": " + needs(missing);
        }
        ModFile.setSwitch(home, mod.id, true);
        return mod.name + ": " + Ui.t("установлен и включён. Перезапустите игру.", "installed and turned on. Restart the game.");
    }

    static String sourceOnly(String name) {
        return name + ": " + Ui.t(
                "это исходный код для ПК, телефон не может его собрать. Нужна версия WebAssembly (.hmod): её делает tools/android_mod.py.",
                "this is source code for a PC, which a phone can't build. It needs the WebAssembly version (.hmod), which tools/android_mod.py makes.");
    }

    static String needs(List<String> missing) {
        return Ui.t("сначала установите и включите: ", "first install and turn on: ") + String.join(", ", missing);
    }

    /** This process's Rust target: a 32-bit game on a 64-bit phone opens no library. */
    static String target() {
        return android.os.Process.is64Bit() && Build.SUPPORTED_64_BIT_ABIS.length > 0
                ? ModFile.target(Build.SUPPORTED_64_BIT_ABIS[0]) : "";
    }
}
