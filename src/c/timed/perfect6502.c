/*
 Copyright (c) 2010,2014 Michael Steil, Brian Silverman, Barry Silverman

 Permission is hereby granted, free of charge, to any person obtaining a copy
 of this software and associated documentation files (the "Software"), to deal
 in the Software without restriction, including without limitation the rights
 to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
 copies of the Software, and to permit persons to whom the Software is
 furnished to do so, subject to the following conditions:

 The above copyright notice and this permission notice shall be included in
 all copies or substantial portions of the Software.

 THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
 AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
 OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
 THE SOFTWARE.
 */

#include <stdio.h>
#include "types.h"
#include "netlist_sim.h"
/* nodes & transistors */
#include "netlist_6502.h"
/* per-node capacitances, from the visual6502 layout geometry */
#include "netlist_6502_caps.h"
/* visual6502 signal names, so that engine diagnostics are readable */
#include "nodenames.h"

static const char *
node_name(nodenum_t n)
{
	if (n < NODENAMES_COUNT && nodenames[n])
		return nodenames[n];
	return "(unnamed)";
}

/************************************************************
 *
 * 6502-specific Interfacing
 *
 ************************************************************/

uint16_t
t_readAddressBus(void *state)
{
	return (uint16_t)t_readNodes(state, 16, (nodenum_t[]){ ab0, ab1, ab2, ab3, ab4, ab5, ab6, ab7, ab8, ab9, ab10, ab11, ab12, ab13, ab14, ab15 });
}

uint8_t
t_readDataBus(void *state)
{
	return (uint8_t)t_readNodes(state, 8, (nodenum_t[]){ db0, db1, db2, db3, db4, db5, db6, db7 });
}

void
t_writeDataBus(void *state, uint8_t d)
{
	t_writeNodes(state, 8, (nodenum_t[]){ db0, db1, db2, db3, db4, db5, db6, db7 }, d);
}

BOOL
t_readRW(void *state)
{
	return t_isNodeHigh(state, rw);
}

uint8_t
t_readA(void *state)
{
	return (uint8_t)t_readNodes(state, 8, (nodenum_t[]){ a0,a1,a2,a3,a4,a5,a6,a7 });
}

uint8_t
t_readX(void *state)
{
	return (uint8_t)t_readNodes(state, 8, (nodenum_t[]){ x0,x1,x2,x3,x4,x5,x6,x7 });
}

uint8_t
t_readY(void *state)
{
	return (uint8_t)t_readNodes(state, 8, (nodenum_t[]){ y0,y1,y2,y3,y4,y5,y6,y7 });
}

uint8_t
t_readP(void *state)
{
	return (uint8_t)t_readNodes(state, 8, (nodenum_t[]){ p0,p1,p2,p3,p4,p5,p6,p7 });
}

uint8_t
t_readIR(void *state)
{
	return (uint8_t)t_readNodes(state, 8, (nodenum_t[]){ notir0,notir1,notir2,notir3,notir4,notir5,notir6,notir7 }) ^ 0xFF;
}

uint8_t
t_readSP(void *state)
{
	return (uint8_t)t_readNodes(state, 8, (nodenum_t[]){ s0,s1,s2,s3,s4,s5,s6,s7 });
}

uint8_t
t_readPCL(void *state)
{
	return (uint8_t)t_readNodes(state, 8, (nodenum_t[]){ pcl0,pcl1,pcl2,pcl3,pcl4,pcl5,pcl6,pcl7 });
}

uint8_t
t_readPCH(void *state)
{
	return (uint8_t)t_readNodes(state, 8, (nodenum_t[]){ pch0,pch1,pch2,pch3,pch4,pch5,pch6,pch7 });
}

uint16_t
t_readPC(void *state)
{
	return (uint16_t)((uint16_t)t_readPCH(state) << 8) | ((uint16_t)t_readPCL(state));
}

/************************************************************
 *
 * Main Clock Loop
 *
 ************************************************************/

BOOL
t_step(void *state)
{
	BOOL clk = t_isNodeHigh(state, clk0);

	/* invert clock */
	t_setNode(state, clk0, !clk);
	t_recalcNodeList(state);

	return !clk;
}

void *
t_initAndResetChip(void)
{
	/* set up data structures for efficient emulation */
	nodenum_t nodes = sizeof(t_netlist_6502_node_is_pullup)/sizeof(*t_netlist_6502_node_is_pullup);
	nodenum_t transistors = sizeof(t_netlist_6502_transdefs)/sizeof(*t_netlist_6502_transdefs);
	void *state = t_setupNodesAndTransistors(t_netlist_6502_transdefs,
										   t_netlist_6502_node_is_pullup,
										   nodes,
										   transistors,
										   vss,
										   vcc);

	nl_set_capacitances(state, netlist_6502_node_capacitance,
	                    sizeof(netlist_6502_node_capacitance) /
	                    sizeof(*netlist_6502_node_capacitance));

	t_setNode(state, res, 0);
	t_setNode(state, clk0, 1);
	t_setNode(state, rdy, 1);
	t_setNode(state, so, 0);
	t_setNode(state, irq, 1);
	t_setNode(state, nmi, 1);

	t_stabilizeChip(state);

	/* hold RESET for 8 cycles */
	for (int i = 0; i < 16; i++)
		t_step(state);

	/* release RESET */
	t_setNode(state, res, 1);
	t_recalcNodeList(state);

	return state;
}

void
t_destroyChip(void *state)
{
    t_destroyNodesAndTransistors(state);
}

/************************************************************
 *
 * Tracing/Debugging
 *
 ************************************************************/

void
t_chipStatus(void *state)
{
	BOOL clk = t_isNodeHigh(state, clk0);
	uint16_t a = t_readAddressBus(state);
	uint8_t d = t_readDataBus(state);
	BOOL r_w = t_isNodeHigh(state, rw);

	printf("phi0:%d AB:%04X D:%02X RnW:%d PC:%04X A:%02X X:%02X Y:%02X SP:%02X P:%02X IR:%02X",
		   clk,
		   a,
		   d,
		   r_w,
		   t_readPC(state),
		   t_readA(state),
		   t_readX(state),
		   t_readY(state),
		   t_readSP(state),
		   t_readP(state),
		   t_readIR(state));

	if (clk) {
		if (r_w)
		printf(" R$%04X", a);
		else
		printf(" W$%04X=$%02X", a, d);
	}
	printf("\n");
}
