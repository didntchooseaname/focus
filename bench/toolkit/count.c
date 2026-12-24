#include <linux/perf_event.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/resource.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <unistd.h>

int main(int argc, char **argv) {
    if (argc < 2) return 2;
    struct perf_event_attr attr;
    memset(&attr, 0, sizeof attr);
    attr.type = PERF_TYPE_HARDWARE;
    attr.size = sizeof attr;
    attr.config = PERF_COUNT_HW_INSTRUCTIONS;
    attr.disabled = 1;
    attr.inherit = 1;
    attr.enable_on_exec = 1;
    attr.exclude_kernel = 1;
    attr.exclude_hv = 1;
    int gate[2];
    if (pipe(gate) != 0) return 2;
    pid_t child = fork();
    if (child == 0) {
        char go;
        close(gate[1]);
        if (read(gate[0], &go, 1) != 1) _exit(127);
        close(gate[0]);
        execvp(argv[1], argv + 1);
        perror(argv[1]);
        _exit(127);
    }
    close(gate[0]);
    int fd = (int)syscall(SYS_perf_event_open, &attr, child, -1, -1, 0);
    if (fd < 0) perror("perf_event_open");
    if (write(gate[1], "g", 1) != 1) return 2;
    close(gate[1]);
    int status = 0;
    struct rusage use;
    wait4(child, &status, 0, &use);
    uint64_t instructions = 0;
    if (fd >= 0 && read(fd, &instructions, sizeof instructions) != sizeof instructions) instructions = 0;
    double user = use.ru_utime.tv_sec + use.ru_utime.tv_usec / 1e6;
    double system = use.ru_stime.tv_sec + use.ru_stime.tv_usec / 1e6;
    fprintf(stderr, "{\"instructions\": %llu, \"user_s\": %.6f, \"system_s\": %.6f, \"peak_kib\": %ld, \"status\": %d}\n",
            (unsigned long long)instructions, user, system, use.ru_maxrss, WEXITSTATUS(status));
    return WEXITSTATUS(status);
}
