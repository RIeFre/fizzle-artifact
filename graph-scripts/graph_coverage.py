#!/usr/bin/env python3

import matplotlib.pyplot as plt
import numpy as np
from enum import Enum
import glob
import pandas as pd
import tqdm
from matplotlib.ticker import FormatStrFormatter

base_file_path_aflnet = './02-profuzzbench-libafl/out-aflnet'
base_file_path_fizzle = './02-profuzzbench-libafl/out-fizzle'
base_file_path_nyxnet = './02-profuzzbench-libafl/out-preload'

program_names = ['bftpd', 'dcmtk', 'dnsmasq', 'exim', 'kamailio', 'lightftp', 'live555', 'openssh', 'openssl', 'proftpd', 'pureftpd', 'tinydtls']
#program_names = ['exim','kamailio','openssh','tinydtls']#,'live555']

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
                                        'run': [i],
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

## READ IN NYX-NET DATA

total_df = pd.concat([nyxnet_df, aflnet_df, fizzle_df], ignore_index=False)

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

program_names = ['bftpd', 'dcmtk', 'dnsmasq', 'exim', 'kamailio', 'lightftp', 'live555', 'openssh', 'openssl', 'proftpd', 'pureftpd', 'tinydtls']
# program_names = ['exim', 'kamailio','openssh','tinydtls']
# fig, axes = plt.subplots()
# fig, axes = plt.subplots(2, 2, figsize=(18,16))
fig, axes = plt.subplots(3, 4, figsize=(18,16))

# fig, axes = plt.subplots(1, 4, figsize=(14,3))
#plot_col_dict = {
#    'exim': 3,
#    'kamailio': 0,
#    'openssh': 1,
#    'tinydtls': 2,
#}

color_dict = {
    'nyxnet' : '#FC9335',
    'aflnet' : '#1D438A',
    'fizzle' : '#17874F',
}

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
        time = row['time']/60/60
        run_num = row['run']
        
        if time in mins:
            #the time step already exists in min just add to appropriate index based on run number
            mins[time][run_num] = val if (mins[time][run_num] < val) else mins[time][run_num]
            maxs[time][run_num] = val if (maxs[time][run_num] < val) else maxs[time][run_num]
            avgs[time][run_num] = val if (avgs[time][run_num] < val) else avgs[time][run_num]
        else:
            #the time step does not exist so make an empty array of nan first
            mins[time] = mins[prev_time].copy() if prev_time is not None else [np.NINF] * 10
            maxs[time] = maxs[prev_time].copy() if prev_time is not None else [np.NINF] * 10
            avgs[time] = avgs[prev_time].copy() if prev_time is not None else [np.NINF] * 10

            mins[time][run_num] = val if (mins[time][run_num] < val) else mins[time][run_num]
            maxs[time][run_num] = val if (maxs[time][run_num] < val) else maxs[time][run_num]
            avgs[time][run_num] = val if (avgs[time][run_num] < val) else avgs[time][run_num]
        prev_time = time
    last_idx = max(1, round(list(mins.keys())[-1])) if len(mins.keys()) > 0 else 1
    mins[last_idx] = mins[list(mins.keys())[-1]] if len(mins.keys()) > 0 else [np.NINF] * 10
    maxs[last_idx] = maxs[list(maxs.keys())[-1]] if len(maxs.keys()) > 0 else [np.NINF] * 10
    avgs[last_idx] = avgs[list(avgs.keys())[-1]] if len(avgs.keys()) > 0 else [np.NINF] * 10

    #plug all the np.ninf holes with np.nan
    for key in mins.keys():
        mins[key] = [np.nan if np.isneginf(x) else x for x in mins[key]] if np.NINF in mins[key] else mins[key]
        maxs[key] = [np.nan if np.isneginf(x) else x for x in maxs[key]] if np.NINF in maxs[key] else maxs[key]
        avgs[key] = [np.nan if np.isneginf(x) else x for x in avgs[key]] if np.NINF in avgs[key] else avgs[key]

    #at the end and condense the arrays in max, mins, and avgs accordingly
    for key in mins.keys():
        mins[key] = np.nanmin(mins[key])
        maxs[key] = np.nanmax(maxs[key])
        avgs[key] = np.nanmean(avgs[key])

    return mins, maxs, avgs

for program_name in program_names:

    # Preplot settings
#    ax = axes[plot_col_dict[program_name]]
    ax = axes[plot_row_dict[program_name], plot_col_dict[program_name]]
    ax.set_title(program_name, fontsize=15)

    ax.tick_params(axis='y', which='major', labelsize=12)
    # ax.set_ylim(0, 0.5)
    # Create an x-axis label if the plot is in the first column
    if (plot_col_dict[program_name] == 0):
        ax.set_ylabel("Branches Reached ", fontsize=15)

    # Get data
    program_condition = (total_df['program'] == program_name)
    aflnet_condition = (total_df['fuzzer'] == 'aflnet')
    nyx_net_condition = (total_df['fuzzer'] == 'nyx-net')
    fizzle_condition = (total_df['fuzzer'] == 'fizzle')



    # # Plot aflnet results
    minval, maxval, avg = stats(total_df[program_condition & aflnet_condition], 'aflnet', program_name)
    print(f'aflnet indices={[x for x in minval.keys()]}')

    last_hour = list(minval.keys())[-1]
    print(f'last_hour={last_hour}')
    ax.set_xlim(0, last_hour)
#    ax.set_xticks(list(range(0, last_hour + 1, max(last_hour // 6, 1))))
#    ax.set_xticklabels([item.get_text() + 'h' for item in ax.get_xticklabels()], fontsize=12)
    
    ax.plot([x for x in minval.keys()], avg.values(), label='AFLNet', linestyle='--', zorder=2, color=color_dict['aflnet'])
    ax.fill_between([x for x in minval.keys()], minval.values(), maxval.values(), alpha=0.3, color=color_dict['aflnet'])

    # Plot nyx-net results
    minval, maxval, avg = stats(total_df[program_condition & nyx_net_condition], 'nyxnet', program_name)
    print(f'nyxnet indices={[x for x in minval.keys()]}')
    ax.plot([x for x in minval.keys()], avg.values(), label='Nyx-Net', linestyle=':', linewidth=2, zorder=3, color=color_dict['nyxnet'])
    ax.fill_between([x for x in minval.keys()], minval.values(), maxval.values(), alpha=0.3, color=color_dict['nyxnet'])

    # Plot fizzle results
    minval, maxval, avg = stats(total_df[program_condition & fizzle_condition], 'fizzle', program_name)
    print(f'fizzle indices={[x for x in minval.keys()]}')
    ax.plot([x for x in minval.keys()], avg.values(), label='Fizzle', linestyle='-', linewidth=2, zorder=3, color=color_dict['fizzle'])
    ax.fill_between([x for x in minval.keys()], minval.values(), maxval.values(), alpha=0.3, color=color_dict['fizzle'])

    ax.set_ylim(bottom=0)
plt.tight_layout()
plt.savefig('./results/claim3-coverage-profuzzbench.pdf')
