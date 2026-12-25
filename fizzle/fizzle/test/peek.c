// MSG_PEEK must leave the data for the next read (ippserver looks at the first
// byte of a connection to detect TLS; Fizzle used to consume it).
// Serves one connection on 127.0.0.1:1631 and prints "ok" if it reads "POST /"
// (Fizzle ends a round with its own exit status).
// Natively: ./peek & printf 'POST /' | nc 127.0.0.1 1631
// Under a libfizzle.so whose configuration feeds that address from
// fizzle-plugin-libafl-stream, the same bytes framed on stdin:
//   printf '\0\0\0\12\0\0\0\6POST /' | LD_PRELOAD=libfizzle.so ./peek
#include <arpa/inet.h>
#include <stdio.h>
#include <string.h>
#include <sys/socket.h>
#include <unistd.h>

static int failed(int step) {
    fprintf(stderr, "wrong data in step %d\n", step);
    return step;
}

int main() {
    char buf[16];
    int one = 1, l = socket(AF_INET, SOCK_STREAM, 0);
    struct sockaddr_in a = {.sin_family = AF_INET, .sin_port = htons(1631)}, peer;
    socklen_t len = sizeof peer;
    a.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    setsockopt(l, SOL_SOCKET, SO_REUSEADDR, &one, sizeof one);
    if (bind(l, (struct sockaddr *)&a, sizeof a) || listen(l, 1)) return 2;
    int c = accept(l, (struct sockaddr *)&peer, &len);
    if (c < 0) return 3;
    if (recv(c, buf, 1, MSG_PEEK) != 1 || buf[0] != 'P') return failed(4);
    if (recv(c, buf, 4, MSG_PEEK) != 4 || memcmp(buf, "POST", 4)) return failed(5);
    if (recv(c, buf, 2, 0) != 2 || memcmp(buf, "PO", 2)) return failed(6);
    if (recv(c, buf, 1, MSG_PEEK) != 1 || buf[0] != 'S') return failed(7);
    if (read(c, buf, sizeof buf) != 4 || memcmp(buf, "ST /", 4)) return failed(8);
    fprintf(stderr, "ok\n");
    return 0;
}
