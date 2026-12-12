// Exim's BDAT end-of-message check: write a descriptor-backed stream, then
// fseek(-1, SEEK_CUR) and expect to read back the last byte written. Flushing
// the FILE* buffer must not advance the stream position a second time.
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>

int main() {
    char path[] = "/tmp/fizzle-fseek-XXXXXX";
    int fd = mkstemp(path);
    assert(fd >= 0);
    unlink(path);

    FILE* file = fdopen(fd, "w+");
    assert(file != NULL);

    fprintf(file, "%s-D\n", "id");
    assert(fwrite("X\n", 1, 2, file) == 2);
    for (const char* s = "Hello\n"; *s; s++)
        assert(fputc(*s, file) == *s);
    assert(ftell(file) == 13);

    assert(fseek(file, -1, SEEK_CUR) == 0);
    assert(ftell(file) == 12);
    int c = fgetc(file);
    printf("fgetc() after fseek(-1, SEEK_CUR) -> %d\n", c);
    assert(c == '\n');

    assert(fflush(file) == 0);
    assert(ftell(file) == 13);
    assert(fseek(file, 0, SEEK_END) == 0);
    assert(ftell(file) == 13);

    fclose(file);
    return 0;
}
