#!/usr/bin/env python3

import matplotlib.pyplot as plt
import numpy as np
from enum import Enum
import glob
import pandas as pd
import tqdm
import scipy.stats
import itertools

base_file_path_aflnet = './03-multi-libafl/out-aflnet'
base_file_path_fizzle = './03-multi-libafl/out-fizzle'
base_file_path_fizzlesport = './03-multi-libafl/out-fizzlesport'
base_file_path_nyxnet = './03-multi-libafl/out-preload'

program_names = ['unbound','mariadb','redis','filezilla']


## READ IN FIZZLESPORT DATA
#pull in all files that have a 'reached' in base_file_path/program-libafl-aflnet-*/
fizzlesport_df = pd.DataFrame(columns=['time', 'execs', 'run', 'program', 'fuzzer'])
for program in tqdm.tqdm(program_names):
    for i in range(10): 
        fizzle_files = glob.glob(f'{base_file_path_fizzlesport}/{program}/queue/*reached*')
        # print(fizzle_files)
        # print(f'{base_file_path_fizzlesport}/{program}-libafl-fizzlesport-{i}/queue/*reached*')
        for file in fizzle_files:
            #pull out the time, reached, edges, run, and program and append it to the df
            df = pd.DataFrame({'time': [int(list(filter(lambda x: 'time:' in x, file.split(',')))[0][len('time:'):])],
                                        'execs': [int(list(filter(lambda x: 'execs:' in x, file.split(',')))[0][len('execs:'):])],
                                        'run': i,
                                        'program': [program],
                                        'fuzzer': 'fizzlesport'})
            fizzlesport_df = pd.concat([fizzlesport_df, df], ignore_index=True)
            
        #sort aflnet to be by time and in order
        fizzlesport_df = fizzlesport_df.sort_values(by=['program', 'run', 'time'])

## READ IN AFLNET DATA
#pull in all files that have a 'reached' in base_file_path/program-libafl-aflnet-*/
aflnet_df = pd.DataFrame(columns=['time', 'execs', 'run', 'program', 'fuzzer'])
for program in tqdm.tqdm(program_names):
    #loop through the 10 runs and pull in all of the relevant files
    for i in range(10): 
        aflnet_files = glob.glob(f'{base_file_path_aflnet}/{program}/queue/*reached*')
        for file in aflnet_files:
            #pull out the time, reached, edges, run, and program and append it to the df
            df = pd.DataFrame({'time': [int(list(filter(lambda x: 'time:' in x, file.split(',')))[0][len('time:'):])],
                                        'execs': [int(list(filter(lambda x: 'execs:' in x, file.split(',')))[0][len('execs:'):])],
                                        'run': [i],
                                        'program': [program],
                                        'fuzzer': ['aflnet']})
            aflnet_df = pd.concat([aflnet_df, df], ignore_index=True)
            
        #sort aflnet to be by time and in order
        aflnet_df = aflnet_df.sort_values(by=['program', 'run', 'time'])

## READ IN FIZZLE DATA
#pull in all files that have a 'reached' in base_file_path/program-libafl-aflnet-*/
fizzle_df = pd.DataFrame(columns=['time', 'execs', 'run', 'program', 'fuzzer'])
for program in tqdm.tqdm(program_names):
    for i in range(10): 
        fizzle_files = glob.glob(f'{base_file_path_fizzle}/{program}/queue/*reached*')
        for file in fizzle_files:
            #pull out the time, reached, edges, run, and program and append it to the df
            df = pd.DataFrame({'time': [int(list(filter(lambda x: 'time:' in x, file.split(',')))[0][len('time:'):])],
                                        'execs': [int(list(filter(lambda x: 'execs:' in x, file.split(',')))[0][len('execs:'):])],
                                        'run': i,
                                        'program': [program],
                                        'fuzzer': 'fizzle'})
            fizzle_df = pd.concat([fizzle_df, df], ignore_index=True)
            
        #sort aflnet to be by time and in order
        fizzle_df = fizzle_df.sort_values(by=['program', 'run', 'time'])


## READ IN NYX-NET DATA
#pull in all files that have a 'reached' in base_file_path/program-libafl-aflnet-*/
nyxnet_df = pd.DataFrame(columns=['time', 'execs', 'run', 'program', 'fuzzer'])
for program in tqdm.tqdm(program_names):
    for i in range(10): 
        nyxnet_files = glob.glob(f'{base_file_path_nyxnet}/{program}/queue/*reached*')
        for file in nyxnet_files:
            #pull out the time, reached, edges, run, and program and append it to the df
            df = pd.DataFrame({'time': [int(list(filter(lambda x: 'time:' in x, file.split(',')))[0][len('time:'):])],
                                        'execs': [int(list(filter(lambda x: 'execs:' in x, file.split(',')))[0][len('execs:'):])],
                                        'run': i,
                                        'program': [program],
                                        'fuzzer': 'nyx-net'})
            nyxnet_df = pd.concat([nyxnet_df, df], ignore_index=True)
            
        #sort aflnet to be by time and in order
        nyxnet_df = nyxnet_df.sort_values(by=['program', 'run', 'time'])


total_df = pd.concat([nyxnet_df, aflnet_df, fizzle_df,fizzlesport_df], ignore_index=False)

# program_names = ['bftpd', 'dcmtk', 'dnsmasq', 'exim', 'kamailio', 'lightftp', 'live555', 'openssh', 'openssl', 'proftpd', 'pureftpd', 'tinydtls']
program_names = ['filezilla','mariadb','unbound','redis']

# fig, axes = plt.subplots()
fig, ax = plt.subplots(1, 1, figsize=(10,5))

color_dict = {
    'nyxnet' : '#FC9335',
    'aflnet' : '#1D438A',
    'fizzle' : '#17874F',
    'fizzlesport': ''
}


# Calculate the exec per second for each of the 10 runs and error bar for each passed program and fuzzer
def stats(input_df, confindence_level=0.9, how_many_runs=10):
    # Sort by elapsed_hours, then calculate the min, max, and avg based on the 'most recent' stability reporting at each timestamp
    # sorted_df = input_df.sort_values(by=['time'])
    track_stability = [-1] * 10

    means = {'aflnet':[], 'nyxnet':[], 'fizzle':[], 'fizzlesport':[]}
    
    for i in range(how_many_runs):
        run_condition = (input_df['run'] == i)
        aflnet_condition = (input_df['fuzzer'] == 'aflnet')
        nyx_net_condition = (input_df['fuzzer'] == 'nyx-net')
        fizzle_condition = (input_df['fuzzer'] == 'fizzle')
        fizzlesport_condition = (input_df['fuzzer'] == 'fizzlesport')

        try:
            last_row = input_df[run_condition & aflnet_condition].tail(1)
            exec_sec = float((last_row['execs'] / last_row['time']).iloc[0])
            means['aflnet'].append(exec_sec)
        except (IndexError,ZeroDivisionError):
            pass
            # print(f'Warning Index error for aflnet {program_name}, run {i}.')
            # means['aflnet'].append(exec_sec)

        try:
            last_row = input_df[run_condition & nyx_net_condition].tail(1)
            exec_sec = float((last_row['execs'] / last_row['time']).iloc[0])
            means['nyxnet'].append(exec_sec)
        except (IndexError,ZeroDivisionError):
            pass
            # print(f'Warning Index error for nyxnet {program_name}, run {i}.')
            # means['aflnet'].append(exec_sec)
        
        try:
            last_row = input_df[run_condition & fizzle_condition].tail(1)
            exec_sec = float((last_row['execs'] / last_row['time']).iloc[0])
            means['fizzle'].append(exec_sec)
        except (IndexError,ZeroDivisionError):
            pass
            # print(f'Warning Index error for fizzle {program_name}, run {i}.')
            # means['aflnet'].append(exec_sec)

        try:
            last_row = input_df[run_condition & fizzlesport_condition].tail(1)
            exec_sec = float((last_row['execs'] / last_row['time']).iloc[0])
            means['fizzlesport'].append(exec_sec)
        except (IndexError,ZeroDivisionError):
            pass
            # print(f'Warning Index error for fizzlesport {program_name}, run {i}.')
            # means['aflnet'].append(exec_sec)
        # print(means['fizzlesport'])
        
    # confidence interval
    ci = {}

    fuzzer = 'aflnet'
    ci[fuzzer] = scipy.stats.t.interval(confindence_level, df=len(means[fuzzer])-1, loc=0, scale=np.std(means[fuzzer], ddof=1) / np.sqrt(len(means[fuzzer])))

    fuzzer = 'nyxnet'
    ci[fuzzer] = scipy.stats.t.interval(confindence_level, df=len(means[fuzzer])-1, loc=0, scale=np.std(means[fuzzer], ddof=1) / np.sqrt(len(means[fuzzer])))

    fuzzer = 'fizzle'
    ci[fuzzer] = scipy.stats.t.interval(confindence_level, df=len(means[fuzzer])-1, loc=0, scale=np.std(means[fuzzer], ddof=1) / np.sqrt(len(means[fuzzer])))

    fuzzer = 'fizzlesport'
    ci[fuzzer] = scipy.stats.t.interval(confindence_level, df=len(means[fuzzer])-1, loc=0, scale=np.std(means[fuzzer], ddof=1) / np.sqrt(len(means[fuzzer])))
    # ci = stats.t.interval(confindence_level, df=len(d)-1, loc=np.mean(d), scale=np.std(d, ddof=1) / np.sqrt(len(d)))

    return means, ci

means = {'AFLNet':[],'Nyx-Net':[],'Fizzle':[],'Fizzle-PCR':[]}
cis = {'AFLNet':[],'Nyx-Net':[],'Fizzle':[],'Fizzle-PCR':[]}
for program_name in program_names:
    program_condition = (total_df['program'] == program_name)

    mean,ci =  stats(total_df[program_condition])

    means['AFLNet'].append(np.mean(mean['aflnet']))
    cis['AFLNet'].append(ci['aflnet'])

    means['Nyx-Net'].append(np.mean(mean['nyxnet']))
    cis['Nyx-Net'].append(ci['nyxnet'])

    means['Fizzle'].append(np.mean(mean['fizzle']))
    cis['Fizzle'].append(ci['fizzle'])

    means['Fizzle-PCR'].append(np.nanmean(mean['fizzlesport']))
    cis['Fizzle-PCR'].append(ci['fizzlesport'])

x = np.arange(len(program_names))  # the label locations
width = 0.2  # the width of the bars
multiplier = 0

patterns = itertools.cycle(("//", "\\\\", "XX", ".."))


for attribute, measurement in means.items():
    offset = width * multiplier
    rects = ax.bar(x + offset, measurement, width, label=attribute)
    ax.errorbar(x + offset, measurement, yerr=np.abs(np.array(cis[attribute]).transpose()),ecolor='k', ls='', lw=2, fmt="none", capsize=3.4, capthick=2.)
    # ax.bar_label(rects, fmt="%.2f", padding=cis[attribute][0][1])
    multiplier += 1

    pattern = next(patterns)
    i = 0
    for bar in rects:
        #manually label the bars to avoid collision with error
        # yval = bar.get_height() 
        # ax.text(bar.get_x() + bar.get_width() / 2, yval+ cis[attribute][i][1]*1.2, round(yval, 2), ha='center', va='bottom')
        bar.set_hatch(pattern)
        i += 1

# Add some text for labels, title and custom x-axis tick labels, etc.
ax.set_ylabel('Executions per Second')
ax.set_xticks(x + width, program_names)
ax.legend(loc='upper right', fontsize='large')
# ax.set_yscale('log')
# ax.set_ylim(0, 250)

plt.savefig('results/claim6_multi_execution_speed.pdf')
