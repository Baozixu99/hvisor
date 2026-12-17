// Copyright (c) 2023 Beihang University, Huawei Technologies Co.,Ltd. All rights reserved.
// hvisor is licensed under Mulan PSL v2.
// You can use this software according to the terms and conditions of the Mulan PSL v2.
// You may obtain a copy of Mulan PSL v2 at:
//          http://license.coscl.org.cn/MulanPSL2
// THIS SOFTWARE IS PROVIDED ON AN "AS IS" BASIS, WITHOUT WARRANTIES OF ANY KIND,
// EITHER EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO NON-INFRINGEMENT,
// MERCHANTABILITY OR FIT FOR A PARTICULAR PURPOSE.
// See the Mulan PSL v2 for more details.

//! ARTIVM doorbell for Root Linux. The shared queues live in guest RAM.
//! The MMIO dispatcher passes an offset relative to the doorbell page.

use crate::device::irqchip::set_ispender;
use crate::error::HvResult;
use crate::event::SHM_SIGNAL_IRQ;
use crate::memory::MMIOAccess;

/// Offset zero accepts a 32-bit word with the zone in bits 31:16 and a
/// reserved service ID in bits 15:0. Reads and warm-up writes signal nothing.
pub fn mmio_artivm_handler(mmio: &mut MMIOAccess, base: usize) -> HvResult {
    if !mmio.is_write {
        mmio.value = 0;
        return Ok(());
    }

    if mmio.address != 0 {
        warn!(
            "ARTIVM ignored doorbell write at offset {:#x}, value {:#x}",
            mmio.address, mmio.value
        );
        return Ok(());
    }

    let word = mmio.value as u32;
    if word == 0 {
        return Ok(());
    }

    let zone = word >> 16;
    debug!(
        "ARTIVM doorbell {:#x}, zone {}, service {}",
        base,
        zone,
        word & 0xffff
    );
    // Only Zone 1 is wired up. Preserve the original fallback for other IDs.
    if zone != 1 {
        warn!(
            "ARTIVM has no mapping for zone {}, using IRQ {}",
            zone, SHM_SIGNAL_IRQ
        );
    }
    set_ispender(SHM_SIGNAL_IRQ / 32, 1 << (SHM_SIGNAL_IRQ % 32));
    Ok(())
}
