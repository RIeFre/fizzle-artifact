// Extended attributes on a real file: under Fizzle the calls must behave as
// they do natively (ProFTPD's mod_copy lists a copied file's attributes;
// Fizzle used to panic in flistxattr). Self-checking: exits 0 natively and
// under libfizzle.so. If the filesystem has no user xattrs, every call must
// fail with ENOTSUP.
#include <assert.h>
#include <errno.h>
#include <stdlib.h>
#include <string.h>
#include <sys/xattr.h>
#include <unistd.h>

int main() {
    char path[] = "/tmp/fizzle-xattr-XXXXXX";
    int fd = mkstemp(path);
    assert(fd >= 0);

    char buf[256];
    if (fsetxattr(fd, "user.fizzle", "v", 1, 0) != 0) {
        assert(errno == ENOTSUP);
        assert(flistxattr(fd, buf, sizeof buf) <= 0);
        assert(getxattr(path, "user.fizzle", buf, sizeof buf) == -1);
        unlink(path);
        return 0;
    }

    static const char one[] = "user.fizzle";
    assert(flistxattr(fd, buf, sizeof buf) == sizeof one);
    assert(memcmp(buf, one, sizeof one) == 0);
    assert(listxattr(path, buf, sizeof buf) == sizeof one);
    assert(llistxattr(path, buf, sizeof buf) == sizeof one);
    assert(flistxattr(fd, NULL, 0) == sizeof one);  // size query

    assert(fgetxattr(fd, "user.fizzle", buf, sizeof buf) == 1 && buf[0] == 'v');
    assert(getxattr(path, "user.fizzle", buf, sizeof buf) == 1);
    assert(lgetxattr(path, "user.fizzle", buf, sizeof buf) == 1);
    assert(getxattr(path, "user.missing", buf, sizeof buf) == -1 && errno == ENODATA);

    assert(setxattr(path, "user.other", "w", 1, 0) == 0);
    assert(setxattr(path, "user.other", "w", 1, XATTR_CREATE) == -1 && errno == EEXIST);
    assert(lsetxattr(path, "user.third", "x", 1, 0) == 0);
    assert(removexattr(path, "user.other") == 0);
    assert(lremovexattr(path, "user.third") == 0);
    assert(fremovexattr(fd, "user.fizzle") == 0);
    assert(flistxattr(fd, buf, sizeof buf) == 0);

    close(fd);
    unlink(path);
    return 0;
}
