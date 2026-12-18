import build.VersionProfile;
import java.io.IOException;
import java.io.OutputStream;
import java.nio.file.FileSystemException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.Comparator;
import java.util.List;
import java.util.jar.Attributes;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;
import java.util.jar.Manifest;
import java.util.stream.Stream;
import javax.tools.JavaCompiler;
import javax.tools.StandardJavaFileManager;
import javax.tools.ToolProvider;

/**
 * Compiles src/recorder using the compiler inside the game's own Java runtime, then packs it into
 * build/minecraft-recorder.jar at the top of the repo, as a Java agent. Run it through build.cmd, in this folder.
 * The classpath comes from the version file the game launches with, so the code is compiled
 * against exactly what it runs against.
 */
public class Build {
    private static final String VERSION = "26.3";
    private static final String AGENT_CLASS = "recorder.Agent";

    public static void main(String[] args) throws Exception {
        VersionProfile profile = VersionProfile.load(VERSION);
        profile.requireInstalled();

        Path output = Path.of("..", "build").normalize();
        Path classes = output.resolve("recorder-classes");
        Path jar = output.resolve("minecraft-recorder.jar");
        deleteRecursively(classes);
        Files.createDirectories(classes);

        List<Path> sources = javaFilesIn(Path.of("src", "recorder"));
        JavaCompiler compiler = ToolProvider.getSystemJavaCompiler();
        try (StandardJavaFileManager files = compiler.getStandardFileManager(null, null, null)) {
            List<String> options = List.of("-d", classes.toString(), "-cp", profile.classpath(), "-Xlint:-options");
            boolean ok = compiler.getTask(null, files, null, options, null,
                    files.getJavaFileObjectsFromPaths(sources)).call();
            if (!ok) {
                System.exit(1);
            }
        }

        writeAgentJar(classes, jar);
        System.out.println("Built " + jar.toAbsolutePath().normalize() + " from " + sources.size() + " files, against Minecraft " + VERSION);
        System.out.println("Add this to your " + VERSION + " installation's JVM arguments:");
        System.out.println("  -javaagent:" + jar.toAbsolutePath().normalize());
    }

    private static List<Path> javaFilesIn(Path dir) throws IOException {
        try (Stream<Path> files = Files.walk(dir)) {
            return files.filter(f -> f.toString().endsWith(".java")).toList();
        }
    }

    /** The manifest's Premain-Class is what makes the jar usable with -javaagent. */
    private static void writeAgentJar(Path classes, Path jar) throws IOException {
        Manifest manifest = new Manifest();
        manifest.getMainAttributes().put(Attributes.Name.MANIFEST_VERSION, "1.0");
        manifest.getMainAttributes().put(new Attributes.Name("Premain-Class"), AGENT_CLASS);

        List<Path> classFiles;
        try (Stream<Path> files = Files.walk(classes)) {
            classFiles = files.filter(Files::isRegularFile).sorted().toList();
        }
        Path temp = jar.resolveSibling(jar.getFileName() + ".tmp");
        try (OutputStream file = Files.newOutputStream(temp);
                JarOutputStream out = new JarOutputStream(file, manifest)) {
            for (Path classFile : classFiles) {
                String name = classes.relativize(classFile).toString().replace('\\', '/');
                out.putNextEntry(new JarEntry(name));
                Files.copy(classFile, out);
                out.closeEntry();
            }
        }
        // Swap the jar in whole. Overwriting it in place while a running game reads from it would crash the game.
        try {
            Files.move(temp, jar, StandardCopyOption.REPLACE_EXISTING);
        } catch (FileSystemException e) {
            Files.deleteIfExists(temp);
            System.err.println("Can't replace " + jar + " because it's in use. Close Minecraft and build again.");
            System.exit(1);
        }
    }

    /** Old classes from deleted sources would otherwise end up in the jar. */
    private static void deleteRecursively(Path dir) throws IOException {
        if (!Files.exists(dir)) {
            return;
        }
        try (Stream<Path> files = Files.walk(dir)) {
            for (Path path : files.sorted(Comparator.reverseOrder()).toList()) {
                Files.delete(path);
            }
        }
    }
}
