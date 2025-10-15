#!/usr/bin/env python3

import matplotlib.pyplot as plt
import numpy as np
from enum import Enum
import glob
import pandas as pd
import tqdm
import scipy.stats
import itertools

base_file_path_aflnet = './results/'
# base_file_path_fizzle = './04-results/out-fizzle-profuzzbench'
# base_file_path_nyxnet = './04-results/out-preload-profuzzbench'

# program_names = ['bftpd', 'dcmtk', 'dnsmasq', 'exim', 'kamailio', 'lightftp', 'live555', 'openssh', 'openssl', 'proftpd', 'pureftpd', 'tinydtls']
program_names = ['bftpd']

## READ IN AFLNET DATA
#pull in all files that have a 'reached' in base_file_path/program-libafl-aflnet-*/
aflnet_df = pd.DataFrame(columns=['time', 'run', 'program', 'fuzzer'])
for program in tqdm.tqdm(program_names):
    #loop through the 10 runs and pull in all of the relevant files
    aflnet_folders = glob.glob(f'{base_file_path_aflnet}/out-bftpd-aflnet_*')
    for i,folder in enumerate(aflnet_folders):
        with open(f'{folder}/plot_data') as plot_data:
            lines = [l for l in plot_data.readlines()][1:]

            start_time = int(lines[0].split(',')[0])
            end_time = None
            
            for line in lines:
                line_segments = line.split(',')
                crash_count = int(line_segments[7].strip())
                if crash_count > 0:
                    end_time = int(line_segments[0])
                    break

            if end_time is None:
                df = pd.DataFrame({'time': [np.nan],
                                    'run': [i + 1],
                                    'program': [program],
                                    'fuzzer': ['aflnet']})

            else:
                df = pd.DataFrame({'time': [(end_time - start_time) / 3600],
                                    'run': [i + 1],
                                    'program': [program],
                                    'fuzzer': ['aflnet']})
            aflnet_df = pd.concat([aflnet_df, df], ignore_index=True)
    '''
            aflnet_files = glob.glob(f'{folder}/replayable-crashes/id*')
            if len(aflnet_files) == 0:
                df = pd.DataFrame({'time': [np.nan],
                                    'execs': [np.nan],
                                    'run': [i + 1],
                                    'program': [program],
                                    'fuzzer': ['aflnet']})
            else:
                last_file = sorted(aflnet_files)[-1]
                df = pd.DataFrame({'time': [int(list(filter(lambda x: 'time:' in x, last_file.split(',')))[0][len('time:'):])],
                                    'execs': [int(list(filter(lambda x: 'execs:' in x, last_file.split(',')))[0][len('execs:'):])],
                                    'run': [i + 1],
                                    'program': [program],
                                    'fuzzer': ['aflnet']})
            aflnet_df = pd.concat([aflnet_df, df], ignore_index=True)
    '''
        
    #sort aflnet to be by time and in order
    aflnet_df = aflnet_df.sort_values(by=['program', 'run', 'time'])


TOTAL_TARGETS=1
fig, ax = plt.subplots(1, TOTAL_TARGETS, figsize=(5,5))
if TOTAL_TARGETS == 1:
    ax = [ax]

# Add some text for labels, title and custom x-axis tick labels, etc.
ax[0].set_ylabel('Time to First Crash (hours)')
for i in range(TOTAL_TARGETS):
    ax[i].set_xlabel('Trial Run')
    # ax[i].set_xlim(0,200)
    ax[i].set_ylim(0,3.7)

    #set the top label to be No Crash and convert all nans to be this value
    ax[i].set_xticks(range(1,len(aflnet_df['run']) + 1))
    yticks = ax[i].get_yticklabels()
    aflnet_df.fillna(3.5, inplace=True)
    # nyxnet_data = np.nan_to_num(nyxnet_data, nan=yticks[-1])
    # nyxnet_data = np.nan_to_num(nyxnet_data, nan=yticks[-1])
    yticks[-1] = 'No Crash'

    print(aflnet_df)
    print(yticks)
    ax[i].set_yticklabels(['0', '0.5', '1.0', '1.5', '2.0', '2.5', '3.0', 'No\nCrash'])
    ax[i].plot(aflnet_df['run'], aflnet_df['time'], 'o', color='#1D438A', lw=0.75)
 
plt.tight_layout()

plt.savefig('results/claim2_first_crash.pdf')
