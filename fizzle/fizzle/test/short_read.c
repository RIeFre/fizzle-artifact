// A read that asks for more bytes than are available returns what is there and leaves the rest of the buffer
// alone. Argument: pipe, pipev, eventfd or udp; without one, all four.
#include <arpa/inet.h>
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/eventfd.h>
#include <sys/socket.h>
#include <sys/uio.h>
#include <unistd.h>

static char buf[128];

static void check(ssize_t got, const void *want, size_t len) {
  assert(got == (ssize_t)len);
  assert(memcmp(buf, want, len) == 0);
  for (size_t i = len; i < sizeof(buf); i++) assert(buf[i] == 'x');
  memset(buf, 'x', sizeof(buf));
}

int main(int argc, char **argv) {
  const char *only = argc > 1 ? argv[1] : NULL;
  memset(buf, 'x', sizeof(buf));

  if (!only || !strcmp(only, "pipe")) {
    int p[2];
    assert(pipe(p) == 0);
    assert(write(p[1], "abc", 3) == 3);
    check(read(p[0], buf, 2), "ab", 2);
    check(read(p[0], buf, sizeof(buf)), "c", 1);
    assert(close(p[1]) == 0);
    check(read(p[0], buf, sizeof(buf)), "", 0);
  }
  if (!only || !strcmp(only, "pipev")) {
    int p[2];
    struct iovec v[3] = {{buf, 2}, {buf + 2, 10}, {buf + 12, 20}};
    assert(pipe(p) == 0);
    assert(write(p[1], "abc", 3) == 3);
    check(readv(p[0], v, 3), "abc", 3);
  }
  if (!only || !strcmp(only, "eventfd")) {
    uint64_t five = 5;
    int e = eventfd(5, 0);
    assert(e >= 0);
    check(read(e, buf, 16), &five, 8);
  }
  if (!only || !strcmp(only, "udp")) {
    struct sockaddr_in a = {.sin_family = AF_INET, .sin_port = htons(4711)};
    a.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    int r = socket(AF_INET, SOCK_DGRAM, 0), s = socket(AF_INET, SOCK_DGRAM, 0);
    assert(bind(r, (struct sockaddr *)&a, sizeof(a)) == 0);
    assert(connect(s, (struct sockaddr *)&a, sizeof(a)) == 0);
    assert(write(s, "abc", 3) == 3);
    check(read(r, buf, sizeof(buf)), "abc", 3);
  }
  puts("ok");
  return 0;
}
