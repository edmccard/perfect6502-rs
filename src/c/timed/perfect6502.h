#ifndef INCLUDED_FROM_NETLIST_SIM_C
#define state_t void
#endif

extern state_t *t_initAndResetChip(void);
extern void t_destroyChip(state_t *state);
extern void t_step(state_t *state);
extern void t_chipStatus(state_t *state);
extern unsigned short t_readPC(state_t *state);
extern unsigned char t_readA(state_t *state);
extern unsigned char t_readX(state_t *state);
extern unsigned char t_readY(state_t *state);
extern unsigned char t_readSP(state_t *state);
extern unsigned char t_readP(state_t *state);
extern unsigned int t_readRW(state_t *state);
extern unsigned short t_readAddressBus(state_t *state);
extern void t_writeDataBus(state_t *state, unsigned char);
extern unsigned char t_readDataBus(state_t *state);
extern unsigned char t_readIR(state_t *state);

extern unsigned char memory[65536];
extern unsigned long cycle;
//extern unsigned int transistors;
