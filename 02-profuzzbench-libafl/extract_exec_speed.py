#!/usr/bin/env python3

import os

def main():
    results = []

    for harness in ['aflnet', 'fizzle', 'preload']:
        path = f'out-{harness}-profuzzbench'
        for entry in os.listdir(path):
            parts = entry.split('-')
            if len(parts) != 4  or parts[1] != 'libafl' or parts[2] != harness:
                print(f'ignoring directory "{entry}"')
                continue

            target = parts[0]
            stats_file = os.path.join(path, entry, 'fuzzer_stats')
            fuzz_time = None
            execs_done = None
            with open(stats_file, 'r') as infile:
                for line in infile.readlines():
                    if len(line) <= 2:
                        continue
                    kv = [s.strip() for s in line.split(':')]

                    if len(kv) != 2:
                        continue

                    (key, value) = kv
                    if key == 'fuzz_time':
                        fuzz_time = int(value)
                    elif key == 'execs_done':
                        execs_done = int(value)
            
            if fuzz_time is None or execs_done is None:
                print(f'stats for file "{stats_file}" missing needed info: fuzz_time={fuzz_time}, execs_done={execs_done}')
                continue
            results.append((harness, target, float(execs_done) / float(fuzz_time), execs_done, fuzz_time))

    with open('exec_speed.csv', 'w') as outfile:
        outfile.write('harness,target,exec_speed,executions,seconds\n')
        for (harness, target, exec_speed, executions, seconds) in results:
            outfile.write(f'{harness},{target},{exec_speed:.2f},{executions},{seconds}\n')

if __name__ == '__main__':
    main()

