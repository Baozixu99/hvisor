// Copyright (c) 2025 Syswonder
// hvisor is licensed under Mulan PSL v2.
// You can use this software according to the terms and conditions of the Mulan PSL v2.
// You may obtain a copy of Mulan PSL v2 at:
//     http://license.coscl.org.cn/MulanPSL2
// THIS SOFTWARE IS PROVIDED ON AN "AS IS" BASIS, WITHOUT WARRANTIES OF ANY KIND, EITHER
// EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO NON-INFRINGEMENT, MERCHANTABILITY OR
// FIT FOR A PARTICULAR PURPOSE.
// See the Mulan PSL v2 for more details.
//
// Syswonder Website:
//      https://www.syswonder.org
//
// Authors:
//
use crate::{
    arch::zone::HvArchZoneConfig,
    config::*,
    consts::{HV_MEM_POOL_SIZE, PER_CPU_SIZE},
};

pub const BOARD_NAME: &str = "phytium-pi";

pub const BOARD_NCPUS: usize = 4;

pub const ROOT_ZONE_DTB_ADDR: u64 = 0xa0000000;
pub const ROOT_ZONE_KERNEL_ADDR: u64 = 0xa0400000;
pub const ROOT_ZONE_ENTRY: u64 = 0xa0400000;
pub const ROOT_ZONE_CPUS: u64 = (1 << 1) | (1 << 0);

pub const ROOT_ZONE_NAME: &str = "root-linux";

// Match /reserved-memory/hvisor@90100000 in linux1.dts. The linker limits
// the image (including BSS) to 4 MiB. Per-CPU storage and frames follow it.
const HV_START: u64 = 0x9010_0000;
const HV_END: u64 = 0x9170_0000;
// Exclusive end of U-Boot's low RAM bank, matching /memory@80000000 in linux1.dts.
const ROOT_RAM_END: u64 = 0xfb00_0000;
const _: () = assert!(
    4 * 1024 * 1024 + BOARD_NCPUS * PER_CPU_SIZE + HV_MEM_POOL_SIZE
        <= (HV_END - HV_START) as usize,
    "Increase the Phytium-Pi hvisor reservation in board.rs and linux1.dts"
);

pub const ROOT_ZONE_MEMORY_REGIONS: [HvConfigMemoryRegion; 12] = [
    // Keep hvisor out of Root's Stage-2 RAM identity map.
    HvConfigMemoryRegion {
        mem_type: MEM_TYPE_RAM,
        physical_start: 0x80000000,
        virtual_start: 0x80000000,
        size: HV_START - 0x8000_0000,
    },
    HvConfigMemoryRegion {
        mem_type: MEM_TYPE_RAM,
        physical_start: HV_END,
        virtual_start: HV_END,
        size: ROOT_RAM_END - HV_END,
    },
    // soc@0
    HvConfigMemoryRegion {
        mem_type: MEM_TYPE_IO,
        physical_start: 0x28000000,  
        virtual_start: 0x28000000,
        size: 0x00100000,           
    },
    //iommu
    HvConfigMemoryRegion {
        mem_type: MEM_TYPE_IO,
        physical_start: 0x30000000,  
        virtual_start: 0x30000000,
        size: 0x800000,           
    },
    // GIC
    // HvConfigMemoryRegion {
    //     mem_type: MEM_TYPE_IO,
    //     physical_start: 0x30880000,  
    //     virtual_start: 0x30888000,
    //     size: 0x80000,          
    // },
    // ethernet0
    HvConfigMemoryRegion {
        mem_type: MEM_TYPE_IO,
        physical_start: 0x3200c000,  
        virtual_start: 0x3200c000,
        size: 0x00002000,            // 8KB
    },
    // USB
    HvConfigMemoryRegion {
        mem_type: MEM_TYPE_IO,
        physical_start: 0x31800000,  // usb2@31800000
        virtual_start: 0x31800000,
        size: 0x00080000,            // 512KB
    },
    // USB2 @32800000 - Host Mode
    HvConfigMemoryRegion {
        mem_type: MEM_TYPE_IO,
        physical_start: 0x32800000,
        virtual_start: 0x32800000,
        size: 0x00040000, // 256KB
    },
      // USB2 @32840000 - Host Mode
    HvConfigMemoryRegion {
        mem_type: MEM_TYPE_IO,
        physical_start: 0x32840000,
        virtual_start: 0x32840000,
        size: 0x00040000, // 256KB
    },
    // USB3 @31a08000 - XHCI Controller
    HvConfigMemoryRegion {
        mem_type: MEM_TYPE_IO,
        physical_start: 0x31a08000,
        virtual_start: 0x31a08000,
        size: 0x00018000, // 96KB
    },

    // USB3 @31a28000 - XHCI Controller
    HvConfigMemoryRegion {
        mem_type: MEM_TYPE_IO,
        physical_start: 0x31a28000,
        virtual_start: 0x31a28000,
        size: 0x00018000, // 96KB
    },
    //mailbox
    HvConfigMemoryRegion {
        mem_type: MEM_TYPE_IO,
        physical_start: 0x32a00000,  
        virtual_start: 0x32a00000,
        size: 0x1000,           
    },
    //sram
    HvConfigMemoryRegion {
        mem_type: MEM_TYPE_IO,
        physical_start: 0x32a10000,  
        virtual_start: 0x32a10000,
        size: 0x2000,           
    }
    // // PCIe
    // HvConfigMemoryRegion {
    //     mem_type: MEM_TYPE_IO,
    //     physical_start: 0x40000000,  // pcie@40000000
    //     virtual_start: 0x40000000,
    //     size: 0x10000000,            // 256MB
    // }
       // bus@30800000
       // HvConfigMemoryRegion {
       //     mem_type: MEM_TYPE_IO,
       //     physical_start: 0x30890000,
       //     virtual_start: 0x30890000,
       //     size: 0x1000,
       // }, // serial
];
// eth0 at 0x3200c000 has a separate SPI for each of its eight queues.
// linux1.dts lists SPI offsets 55..58 and 28..31, i.e. INTIDs 87..90 and 60..63.
pub const ROOT_ZONE_IRQS: [u32; 21] = [
    46, 54, 60, 61, 62, 63, 64, 65, 75, 76, 78, 87, 88, 89, 90, 104, 105, 116, 133, 138, 191,
];

pub const ROOT_ARCH_ZONE_CONFIG: HvArchZoneConfig = HvArchZoneConfig {
    gicd_base: 0x30800000,  
    gicd_size: 0x20000,       // 128KB
    gicr_base: 0x30880000,    
    gicr_size: 0x80000,       // 
    gicc_base: 0x0,   
    gicc_size: 0x0,       // 64KB
    gicc_offset: 0x0,         
    gich_base: 0x0,    
    gich_size: 0x0,       // 64KB
    gicv_base: 0x0,    
    gicv_size: 0x0,       // 64KB
    gits_base: 0x0,             
    gits_size: 0x0,
};

// pub const ROOT_ZONE_IVC_CONFIG: [HvIvcConfig; 0] = [];
pub const ROOT_ZONE_IVC_CONFIG: [HvIvcConfig; 1] = [
    HvIvcConfig {
        ivc_id: 0,
        peer_id: 0,
        control_table_ipa: 0x60000000,
        shared_mem_ipa: 0x60001000,
        rw_sec_size: 0,
        out_sec_size: 0x1000,
        interrupt_num: 65,
        max_peers: 2,
    },
];
