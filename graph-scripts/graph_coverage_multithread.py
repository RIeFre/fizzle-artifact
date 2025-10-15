#!/usr/bin/env python3

import matplotlib.pyplot as plt
import numpy as np
from enum import Enum
import glob
import pandas as pd
import tqdm

base_file_path_aflnet = './03-multi-libafl/out-aflnet'
base_file_path_fizzle = './03-multi-libafl/out-fizzle'
base_file_path_nyxnet = './03-multi-libafl/out-preload'

program_names = ['unbound', 'mariadb', 'redis', 'filezilla']

## READ IN AFLNET DATA
#pull in all files that have a 'reached' in base_file_path/program-libafl-aflnet-*/
aflnet_df = pd.DataFrame(columns=['time', 'reached', 'edges', 'run', 'program', 'fuzzer'])
#save the "reached value" that the first for each program
aflnet_first_reached_val = {}
for program in tqdm.tqdm(program_names):
    #loop through the 10 runs and pull in all of the relevant files
    for i in range(10): 
        aflnet_files = glob.glob(f'{base_file_path_aflnet}/{program}/queue/*reached*')
        for file in aflnet_files:
            #pull out the time, reached, edges, run, and program and append it to the df
            df = pd.DataFrame({'time': [int(list(filter(lambda x: 'time:' in x, file.split(',')))[0][len('time:'):])],
                                        'reached': [int(list(filter(lambda x: 'reached:' in x, file.split(',')))[0][len('reached:'):])],
                                        'edges': [int(list(filter(lambda x: 'edges:' in x, file.split(',')))[0][len('edges:'):])],
                                        'run': i,
                                        'program': [program],
                                        'fuzzer': ['aflnet']})
            aflnet_df = pd.concat([aflnet_df, df], ignore_index=True)
            
        #sort aflnet to be by time and in order
        aflnet_df = aflnet_df.sort_values(by=['program', 'run', 'time', 'reached'])

## READ IN FIZZLE DATA
#pull in all files that have a 'reached' in base_file_path/program-libafl-aflnet-*/
fizzle_df = pd.DataFrame(columns=['time', 'reached', 'edges', 'run', 'program', 'fuzzer'])
#save the "reached value" that the first for each program
fizzle_first_reached_val = {}
for program in tqdm.tqdm(program_names):
    for i in range(10): 
        fizzle_files = glob.glob(f'{base_file_path_fizzle}/{program}/queue/*reached*')
        for file in fizzle_files:
            #pull out the time, reached, edges, run, and program and append it to the df
            df = pd.DataFrame({'time': [int(list(filter(lambda x: 'time:' in x, file.split(',')))[0][len('time:'):])],
                                        'reached': [int(list(filter(lambda x: 'reached:' in x, file.split(',')))[0][len('reached:'):])],
                                        'edges': [int(list(filter(lambda x: 'edges:' in x, file.split(',')))[0][len('edges:'):])],
                                        'run': i,
                                        'program': [program],
                                        'fuzzer': 'fizzle'})
            fizzle_df = pd.concat([fizzle_df, df], ignore_index=True)
            
        #sort aflnet to be by time and in order
        fizzle_df = fizzle_df.sort_values(by=['program', 'run', 'time', 'reached'])

## READ IN NYX-NET DATA
#pull in all files that have a 'reached' in base_file_path/program-libafl-aflnet-*/
nyxnet_df = pd.DataFrame(columns=['time', 'reached', 'edges', 'run', 'program', 'fuzzer'])
#save the "reached value" that the first for each program
nyxnet_first_reached_val = {}
for program in tqdm.tqdm(program_names):
    nyxnet_first_reached_val[program] = np.nan
    for i in range(10): 
        nyxnet_files = glob.glob(f'{base_file_path_nyxnet}/{program}/queue/*reached*')
        for file in nyxnet_files:
            #pull out the time, reached, edges, run, and program and append it to the df
            df = pd.DataFrame({'time': [int(list(filter(lambda x: 'time:' in x, file.split(',')))[0][len('time:'):])],
                                        'reached': [int(list(filter(lambda x: 'reached:' in x, file.split(',')))[0][len('reached:'):])],
                                        'edges': [int(list(filter(lambda x: 'edges:' in x, file.split(',')))[0][len('edges:'):])],
                                        'run': i,
                                        'program': [program],
                                        'fuzzer': 'nyx-net'})
            nyxnet_df = pd.concat([nyxnet_df, df], ignore_index=True)
            
        #sort aflnet to be by time and in order
        nyxnet_df = nyxnet_df.sort_values(by=['program', 'run', 'time', 'reached'])

total_df = pd.concat([nyxnet_df, aflnet_df, fizzle_df], ignore_index=False)

#now for each of the fuzzers and each of the programs save the first reached value for each program
first_reached_vals = {}
aflnet_condition = (total_df['fuzzer'] == 'aflnet')
nyx_net_condition = (total_df['fuzzer'] == 'nyx-net')
fizzle_condition = (total_df['fuzzer'] == 'fizzle')

#AFLNET
for program in program_names:
    program_condition = (total_df['program'] == program)

    filtered_df = total_df[ program_condition & aflnet_condition].sort_values(by=['run','time', 'reached'])
    # print(filtered_df.head(90))
    # print()
    # print()
    aflnet_first_reached_val[program] = {}
    for i in range(10):
        run_condition = (filtered_df['run'] == i)
        run_filtered_df = filtered_df[run_condition].head(1)['reached']
        if len(run_filtered_df) == 1:
            #save the rist value
            aflnet_first_reached_val[program][i] = float(run_filtered_df.iloc[0])
        else:
            #nan otherwise
            aflnet_first_reached_val[program][i] = 0
first_reached_vals['aflnet'] = aflnet_first_reached_val

#FIZZLE
for program in program_names:
    program_condition = (total_df['program'] == program)

    filtered_df = total_df[ program_condition & fizzle_condition].sort_values(by=[ 'time', 'reached'])
    fizzle_first_reached_val[program] = {}
    for i in range(10):
        run_condition = (filtered_df['run'] == i)
        run_filtered_df = filtered_df[run_condition].head(1)['reached']
        if len(run_filtered_df) == 1:
            #save the rist value
            fizzle_first_reached_val[program][i] = float(run_filtered_df.iloc[0])
        else:
            #nan otherwise
            fizzle_first_reached_val[program][i] = 0
first_reached_vals['fizzle'] = fizzle_first_reached_val

#NYXNET
for program in program_names:
    program_condition = (total_df['program'] == program)

    filtered_df = total_df[ program_condition & nyx_net_condition].sort_values(by=['run', 'time', 'reached'])
    nyxnet_first_reached_val[program] = {}
    for i in range(10):
        run_condition = (filtered_df['run'] == i)
        run_filtered_df = filtered_df[run_condition].head(1)['reached']
        if len(run_filtered_df) == 1:
            #save the rist value
            nyxnet_first_reached_val[program][i] = float(run_filtered_df.iloc[0])
        else:
            #nan otherwise
            nyxnet_first_reached_val[program][i] = 0
first_reached_vals['nyxnet'] = nyxnet_first_reached_val

print(first_reached_vals)

# program_names = ['bftpd', 'dcmtk', 'dnsmasq', 'exim', 'kamailio', 'lightftp', 'live555', 'openssh', 'openssl', 'proftpd', 'pureftpd', 'tinydtls']
# program_names = ['unbound', 'mariadb', 'redis', 'filezilla']
program_names = ['unbound', 'redis']
# fig, axes = plt.subplots()
# fig, axes = plt.subplots(2, 2, figsize=(9,8))
# fig, axes = plt.subplots(3, 4, figsize=(18,16))
fig,axes = plt.subplots(1,2, figsize=(8,4))

plot_col_dict = {
    'unbound': 0,
    'redis': 1,
}

# Calculate min, max, and avg stability for all timestamps
def stats(input_df, fuzzer, program):
    # Sort by elapsed_hours, then calculate the min, max, and avg based on the 'most recent' stability reporting at each timestamp
    sorted_df = input_df.sort_values(by=['time','reached'])
    mins = {}
    maxs = {}
    avgs = {}
    prev_time = None
    for index, row in sorted_df.iterrows():
        val = row['reached'] - np.mean(list(first_reached_vals[fuzzer][program].values()))
        time = row['time']/60/24
        run_num = row['run']
        
        if time in mins:
            #the time step already exists in min just add to appropriate index based on run number
            mins[time][run_num] = val
            maxs[time][run_num] = val
            avgs[time][run_num] = val
        else:
            #the time step does not exist so make an empty array of nan first
            mins[time] = mins[prev_time].copy() if prev_time is not None else [np.nan] * 10
            maxs[time] = maxs[prev_time].copy() if prev_time is not None else [np.nan] * 10
            avgs[time] = avgs[prev_time].copy() if prev_time is not None else [np.nan] * 10

            mins[time][run_num] = val
            maxs[time][run_num] = val
            avgs[time][run_num] = val
        prev_time = time
    #at the end and condense the arrays in max, mins, and avgs accordingly
    for key in mins.keys():
        mins[key] = np.nanmin(mins[key])
        maxs[key] = np.nanmax(maxs[key])
        avgs[key] = np.nanmean(avgs[key])

    return mins, maxs, avgs

for program_name in program_names:

    # Preplot settings
    # ax = axes[plot_row_dict[program_name], plot_col_dict[program_name]]
    ax = axes[plot_col_dict[program_name]]
    ax.set_title(program_name)
#    ax.set_xticklabels([item.get_text() + 'h' for item in ax.get_xticklabels()])

    # Create an x-axis label if the plot is in the first column
    if (plot_col_dict[program_name] == 0):
        ax.set_ylabel("Branches Reached ")

    # Get data
    program_condition = (total_df['program'] == program_name)
    aflnet_condition = (total_df['fuzzer'] == 'aflnet')
    nyx_net_condition = (total_df['fuzzer'] == 'nyx-net')
    fizzle_condition = (total_df['fuzzer'] == 'fizzle')

    # Plot aflnet results
    minval, maxval, avg = stats(total_df[program_condition & aflnet_condition], 'aflnet', program_name)
    ax.set_xlim(0, max(round(list(minval.keys())[-1] if len(minval.keys()) > 0 else 1), 1))
    ax.plot([x for x in minval.keys()], avg.values(), label='aflnet', linestyle='--', zorder=2)
    ax.fill_between([x for x in minval.keys()], minval.values(), maxval.values(), alpha=0.3)

    # Plot nyx-net results
    minval, maxval, avg = stats(total_df[program_condition & nyx_net_condition], 'nyxnet', program_name)
    ax.plot([x for x in minval.keys()], avg.values(), label='nyxnet', linestyle=':', linewidth=2, zorder=3)
    ax.fill_between([x for x in minval.keys()], minval.values(), maxval.values(), alpha=0.3)

    # Plot fizzle results
    minval, maxval, avg = stats(total_df[program_condition & fizzle_condition], 'fizzle', program_name)
    ax.plot([x for x in minval.keys()], avg.values(), label='fizzle', linestyle='-', linewidth=2, zorder=3)
    ax.fill_between([x for x in minval.keys()], minval.values(), maxval.values(), alpha=0.3)

    if (plot_col_dict[program_name] == 1):
        ax.legend(loc='lower center', fontsize='large', bbox_to_anchor=(-0.13, -0.24))

    ax.set_ylim(bottom=0)

plt.savefig('results/claim4_coverage_multithreaded.pdf')

'''
program_names = ['bftpd', 'dcmtk', 'dnsmasq', 'exim', 'kamailio', 'lightftp', 'live555', 'openssh', 'openssl', 'proftpd', 'pureftpd', 'tinydtls']
# program_names = ['dcmtk','pureftpd','lightftp','live555']
# fig, axes = plt.subplots()
# fig, axes = plt.subplots(2, 2, figsize=(9,8))
fig, axes = plt.subplots(3, 4, figsize=(18,16))

# plot_row_dict = {
#     'dcmtk': 0,
#     'pureftpd': 0,
#     'lightftp': 1,
#     'live555': 1,
# }
# plot_col_dict = {
#     'dcmtk': 0,
#     'pureftpd': 1,
#     'lightftp': 0,
#     'live555': 1,
# }

plot_row_dict = {
    'bftpd': 0,
    'dcmtk': 0,
    'dnsmasq': 0,
    'exim': 0,
    'kamailio': 1,
    'lightftp': 1,
    'live555': 1,
    'openssh': 1,
    'openssl': 2,
    'proftpd': 2,
    'pureftpd': 2,
    'tinydtls': 2
}
plot_col_dict = {
    'bftpd': 0,
    'dcmtk': 1,
    'dnsmasq': 2,
    'exim': 3,
    'kamailio': 0,
    'lightftp': 1,
    'live555': 2,
    'openssh': 3,
    'openssl': 0,
    'proftpd': 1,
    'pureftpd': 2,
    'tinydtls': 3
}

for program_name in program_names:

    # Preplot settings
    ax = axes[plot_row_dict[program_name], plot_col_dict[program_name]]
    ax.set_title(program_name)
    ax.set_xticks(range(0,25,4))
    ax.set_xticklabels([item.get_text() + 'h' for item in ax.get_xticklabels()])
    ax.set_xlim(0, 24)
    # ax.set_ylim(0, 102)
    # Create an x-axis label if the plot is in the first column
    if (plot_col_dict[program_name] == 0):
        ax.set_ylabel("Branches ")

    # Get data
    program_filter = (total_df['program'] == program_name)
    fuzzer_filter = (total_df['fuzzer'] == 'nyx-net')

    for i in range(0,10):
        run_filter = (total_df['run'] == i)
        program_df = total_df[program_filter & fuzzer_filter & run_filter]
        ax.plot(program_df['time']/60/24, program_df['reached'])

plt.show()
'''
