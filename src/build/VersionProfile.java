package build;

import java.io.File;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import mcmcp.mcp.Json;

/**
 * Reads .minecraft/versions/ID/ID.json to find the jars a version runs with, so the build compiles
 * against exactly what the game loads. It only reads what the official launcher has downloaded.
 */
public final class VersionProfile {
    private final Path minecraftDir;
    private final String id;
    private final Map<String, Object> json;

    private VersionProfile(Path minecraftDir, String id, Map<String, Object> json) {
        this.minecraftDir = minecraftDir;
        this.id = id;
        this.json = json;
    }

    public static VersionProfile load(String id) throws IOException {
        Path minecraftDir = Path.of(System.getenv("APPDATA"), ".minecraft");
        Path file = minecraftDir.resolve("versions").resolve(id).resolve(id + ".json");
        if (!Files.exists(file)) {
            throw new IOException("Version " + id + " is not installed (no " + file + "). "
                    + "Start it once from the official launcher.");
        }
        return new VersionProfile(minecraftDir, id, Json.asObj(Json.parse(Files.readString(file))));
    }

    /** Stops with a clear message if the official launcher hasn't downloaded everything yet. */
    public void requireInstalled() throws IOException {
        List<Path> needed = new ArrayList<>(libraries());
        needed.add(clientJar());
        List<Path> missing = needed.stream().filter(p -> !Files.exists(p)).toList();
        if (!missing.isEmpty()) {
            throw new IOException(missing.size() + " files are missing for version " + id + ", for example "
                    + missing.getFirst() + ". Start this version once from the official launcher.");
        }
    }

    public String classpath() {
        List<String> entries = new ArrayList<>();
        libraries().forEach(p -> entries.add(p.toString()));
        entries.add(clientJar().toString());
        return String.join(File.pathSeparator, entries);
    }

    private Path clientJar() {
        return minecraftDir.resolve("versions").resolve(id).resolve(id + ".jar");
    }

    /** Library jars for this OS, in the order the version file lists them. */
    private List<Path> libraries() {
        List<Path> paths = new ArrayList<>();
        Path root = minecraftDir.resolve("libraries");
        for (Object entry : Json.asList(json.get("libraries"))) {
            Map<String, Object> library = Json.asObj(entry);
            if (!rulesAllow(library.get("rules"))) {
                continue;
            }
            Map<String, Object> artifact = Json.asObj(Json.asObj(library.get("downloads")).get("artifact"));
            paths.add(root.resolve((String) artifact.get("path")));
        }
        return paths;
    }

    /**
     * Same rules as the official launcher: no rules means allowed, otherwise it starts denied and
     * the last matching rule decides. For libraries, rules only ever check the OS.
     */
    private static boolean rulesAllow(Object rules) {
        if (rules == null) {
            return true;
        }
        boolean allowed = false;
        for (Object entry : Json.asList(rules)) {
            Map<String, Object> rule = Json.asObj(entry);
            if (rule.get("os") == null || osMatches(Json.asObj(rule.get("os")))) {
                allowed = "allow".equals(rule.get("action"));
            }
        }
        return allowed;
    }

    private static boolean osMatches(Map<String, Object> os) {
        if (os.get("name") != null && !os.get("name").equals(currentOs())) {
            return false;
        }
        return os.get("arch") == null || os.get("arch").equals(System.getProperty("os.arch"));
    }

    private static String currentOs() {
        String name = System.getProperty("os.name").toLowerCase(Locale.ROOT);
        if (name.contains("win")) {
            return "windows";
        }
        return name.contains("mac") ? "osx" : "linux";
    }
}
