// Lean compiler output
// Module: Phase2a.Spec
// Imports: public import Init public meta import Init
#include <lean/lean.h>
#if defined(__clang__)
#pragma clang diagnostic ignored "-Wunused-parameter"
#pragma clang diagnostic ignored "-Wunused-label"
#elif defined(__GNUC__) && !defined(__CLANG__)
#pragma GCC diagnostic ignored "-Wunused-parameter"
#pragma GCC diagnostic ignored "-Wunused-label"
#pragma GCC diagnostic ignored "-Wunused-but-set-variable"
#endif
#ifdef __cplusplus
extern "C" {
#endif
lean_object* l_Nat_cast___at___00Dyadic_toRat_spec__0(lean_object*);
uint8_t lean_nat_dec_eq(lean_object*, lean_object*);
lean_object* l_Rat_div(lean_object*, lean_object*);
uint8_t l_Rat_instDecidableLe(lean_object*, lean_object*);
uint8_t l_Rat_blt(lean_object*, lean_object*);
lean_object* l_Rat_neg(lean_object*);
lean_object* l_Rat_sub(lean_object*, lean_object*);
lean_object* l_List_reverse___redArg(lean_object*);
lean_object* l_Rat_mul(lean_object*, lean_object*);
lean_object* l_Rat_add(lean_object*, lean_object*);
uint8_t l_instDecidableEqRat_decEq(lean_object*, lean_object*);
static lean_once_cell_t lp_phase2a_Phase2a_R__min___closed__0_once = LEAN_ONCE_CELL_INITIALIZER;
static lean_object* lp_phase2a_Phase2a_R__min___closed__0;
static lean_once_cell_t lp_phase2a_Phase2a_R__min___closed__1_once = LEAN_ONCE_CELL_INITIALIZER;
static lean_object* lp_phase2a_Phase2a_R__min___closed__1;
static lean_once_cell_t lp_phase2a_Phase2a_R__min___closed__2_once = LEAN_ONCE_CELL_INITIALIZER;
static lean_object* lp_phase2a_Phase2a_R__min___closed__2;
LEAN_EXPORT lean_object* lp_phase2a_Phase2a_R__min;
static lean_once_cell_t lp_phase2a_Phase2a_contract__max___closed__0_once = LEAN_ONCE_CELL_INITIALIZER;
static lean_object* lp_phase2a_Phase2a_contract__max___closed__0;
static lean_once_cell_t lp_phase2a_Phase2a_contract__max___closed__1_once = LEAN_ONCE_CELL_INITIALIZER;
static lean_object* lp_phase2a_Phase2a_contract__max___closed__1;
static lean_once_cell_t lp_phase2a_Phase2a_contract__max___closed__2_once = LEAN_ONCE_CELL_INITIALIZER;
static lean_object* lp_phase2a_Phase2a_contract__max___closed__2;
LEAN_EXPORT lean_object* lp_phase2a_Phase2a_contract__max;
static lean_once_cell_t lp_phase2a_Phase2a_diam__max___closed__0_once = LEAN_ONCE_CELL_INITIALIZER;
static lean_object* lp_phase2a_Phase2a_diam__max___closed__0;
static lean_once_cell_t lp_phase2a_Phase2a_diam__max___closed__1_once = LEAN_ONCE_CELL_INITIALIZER;
static lean_object* lp_phase2a_Phase2a_diam__max___closed__1;
LEAN_EXPORT lean_object* lp_phase2a_Phase2a_diam__max;
static lean_once_cell_t lp_phase2a_Phase2a_absRat___closed__0_once = LEAN_ONCE_CELL_INITIALIZER;
static lean_object* lp_phase2a_Phase2a_absRat___closed__0;
LEAN_EXPORT lean_object* lp_phase2a_Phase2a_absRat(lean_object*);
LEAN_EXPORT lean_object* lp_phase2a_Phase2a_agreementR(lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_phase2a_List_foldl___at___00Phase2a_diamRat_spec__1(lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_phase2a_List_foldl___at___00Phase2a_diamRat_spec__0(lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_phase2a_Phase2a_diamRat(lean_object*);
static lean_once_cell_t lp_phase2a_List_mapTR_loop___at___00Phase2a_couplingStep_spec__0___closed__0_once = LEAN_ONCE_CELL_INITIALIZER;
static lean_object* lp_phase2a_List_mapTR_loop___at___00Phase2a_couplingStep_spec__0___closed__0;
static lean_once_cell_t lp_phase2a_List_mapTR_loop___at___00Phase2a_couplingStep_spec__0___closed__1_once = LEAN_ONCE_CELL_INITIALIZER;
static lean_object* lp_phase2a_List_mapTR_loop___at___00Phase2a_couplingStep_spec__0___closed__1;
LEAN_EXPORT lean_object* lp_phase2a_List_mapTR_loop___at___00Phase2a_couplingStep_spec__0(lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_phase2a_Phase2a_couplingStep(lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_phase2a_Phase2a_contractFactor(lean_object*, lean_object*);
static lean_object* _init_lp_phase2a_Phase2a_R__min___closed__0(void){
_start:
{
lean_object* v___x_1_; lean_object* v___x_2_; 
v___x_1_ = lean_unsigned_to_nat(9u);
v___x_2_ = l_Nat_cast___at___00Dyadic_toRat_spec__0(v___x_1_);
return v___x_2_;
}
}
static lean_object* _init_lp_phase2a_Phase2a_R__min___closed__1(void){
_start:
{
lean_object* v___x_3_; lean_object* v___x_4_; 
v___x_3_ = lean_unsigned_to_nat(10u);
v___x_4_ = l_Nat_cast___at___00Dyadic_toRat_spec__0(v___x_3_);
return v___x_4_;
}
}
static lean_object* _init_lp_phase2a_Phase2a_R__min___closed__2(void){
_start:
{
lean_object* v___x_5_; lean_object* v___x_6_; lean_object* v___x_7_; 
v___x_5_ = lean_obj_once(&lp_phase2a_Phase2a_R__min___closed__1, &lp_phase2a_Phase2a_R__min___closed__1_once, _init_lp_phase2a_Phase2a_R__min___closed__1);
v___x_6_ = lean_obj_once(&lp_phase2a_Phase2a_R__min___closed__0, &lp_phase2a_Phase2a_R__min___closed__0_once, _init_lp_phase2a_Phase2a_R__min___closed__0);
v___x_7_ = l_Rat_div(v___x_6_, v___x_5_);
return v___x_7_;
}
}
static lean_object* _init_lp_phase2a_Phase2a_R__min(void){
_start:
{
lean_object* v___x_8_; 
v___x_8_ = lean_obj_once(&lp_phase2a_Phase2a_R__min___closed__2, &lp_phase2a_Phase2a_R__min___closed__2_once, _init_lp_phase2a_Phase2a_R__min___closed__2);
return v___x_8_;
}
}
static lean_object* _init_lp_phase2a_Phase2a_contract__max___closed__0(void){
_start:
{
lean_object* v___x_9_; lean_object* v___x_10_; 
v___x_9_ = lean_unsigned_to_nat(95u);
v___x_10_ = l_Nat_cast___at___00Dyadic_toRat_spec__0(v___x_9_);
return v___x_10_;
}
}
static lean_object* _init_lp_phase2a_Phase2a_contract__max___closed__1(void){
_start:
{
lean_object* v___x_11_; lean_object* v___x_12_; 
v___x_11_ = lean_unsigned_to_nat(100u);
v___x_12_ = l_Nat_cast___at___00Dyadic_toRat_spec__0(v___x_11_);
return v___x_12_;
}
}
static lean_object* _init_lp_phase2a_Phase2a_contract__max___closed__2(void){
_start:
{
lean_object* v___x_13_; lean_object* v___x_14_; lean_object* v___x_15_; 
v___x_13_ = lean_obj_once(&lp_phase2a_Phase2a_contract__max___closed__1, &lp_phase2a_Phase2a_contract__max___closed__1_once, _init_lp_phase2a_Phase2a_contract__max___closed__1);
v___x_14_ = lean_obj_once(&lp_phase2a_Phase2a_contract__max___closed__0, &lp_phase2a_Phase2a_contract__max___closed__0_once, _init_lp_phase2a_Phase2a_contract__max___closed__0);
v___x_15_ = l_Rat_div(v___x_14_, v___x_13_);
return v___x_15_;
}
}
static lean_object* _init_lp_phase2a_Phase2a_contract__max(void){
_start:
{
lean_object* v___x_16_; 
v___x_16_ = lean_obj_once(&lp_phase2a_Phase2a_contract__max___closed__2, &lp_phase2a_Phase2a_contract__max___closed__2_once, _init_lp_phase2a_Phase2a_contract__max___closed__2);
return v___x_16_;
}
}
static lean_object* _init_lp_phase2a_Phase2a_diam__max___closed__0(void){
_start:
{
lean_object* v___x_17_; lean_object* v___x_18_; 
v___x_17_ = lean_unsigned_to_nat(1u);
v___x_18_ = l_Nat_cast___at___00Dyadic_toRat_spec__0(v___x_17_);
return v___x_18_;
}
}
static lean_object* _init_lp_phase2a_Phase2a_diam__max___closed__1(void){
_start:
{
lean_object* v___x_19_; lean_object* v___x_20_; lean_object* v___x_21_; 
v___x_19_ = lean_obj_once(&lp_phase2a_Phase2a_R__min___closed__1, &lp_phase2a_Phase2a_R__min___closed__1_once, _init_lp_phase2a_Phase2a_R__min___closed__1);
v___x_20_ = lean_obj_once(&lp_phase2a_Phase2a_diam__max___closed__0, &lp_phase2a_Phase2a_diam__max___closed__0_once, _init_lp_phase2a_Phase2a_diam__max___closed__0);
v___x_21_ = l_Rat_div(v___x_20_, v___x_19_);
return v___x_21_;
}
}
static lean_object* _init_lp_phase2a_Phase2a_diam__max(void){
_start:
{
lean_object* v___x_22_; 
v___x_22_ = lean_obj_once(&lp_phase2a_Phase2a_diam__max___closed__1, &lp_phase2a_Phase2a_diam__max___closed__1_once, _init_lp_phase2a_Phase2a_diam__max___closed__1);
return v___x_22_;
}
}
static lean_object* _init_lp_phase2a_Phase2a_absRat___closed__0(void){
_start:
{
lean_object* v___x_23_; lean_object* v___x_24_; 
v___x_23_ = lean_unsigned_to_nat(0u);
v___x_24_ = l_Nat_cast___at___00Dyadic_toRat_spec__0(v___x_23_);
return v___x_24_;
}
}
LEAN_EXPORT lean_object* lp_phase2a_Phase2a_absRat(lean_object* v_r_25_){
_start:
{
lean_object* v___x_26_; uint8_t v___x_27_; 
v___x_26_ = lean_obj_once(&lp_phase2a_Phase2a_absRat___closed__0, &lp_phase2a_Phase2a_absRat___closed__0_once, _init_lp_phase2a_Phase2a_absRat___closed__0);
lean_inc_ref(v_r_25_);
v___x_27_ = l_Rat_blt(v_r_25_, v___x_26_);
if (v___x_27_ == 0)
{
return v_r_25_;
}
else
{
lean_object* v___x_28_; 
v___x_28_ = l_Rat_neg(v_r_25_);
return v___x_28_;
}
}
}
LEAN_EXPORT lean_object* lp_phase2a_Phase2a_agreementR(lean_object* v_coherentEdges_29_, lean_object* v_totalEdges_30_){
_start:
{
lean_object* v___x_31_; uint8_t v___x_32_; 
v___x_31_ = lean_unsigned_to_nat(0u);
v___x_32_ = lean_nat_dec_eq(v_totalEdges_30_, v___x_31_);
if (v___x_32_ == 0)
{
lean_object* v___x_33_; lean_object* v___x_34_; lean_object* v___x_35_; 
v___x_33_ = l_Nat_cast___at___00Dyadic_toRat_spec__0(v_coherentEdges_29_);
v___x_34_ = l_Nat_cast___at___00Dyadic_toRat_spec__0(v_totalEdges_30_);
v___x_35_ = l_Rat_div(v___x_33_, v___x_34_);
lean_dec_ref(v___x_33_);
return v___x_35_;
}
else
{
lean_object* v___x_36_; 
lean_dec(v_totalEdges_30_);
lean_dec(v_coherentEdges_29_);
v___x_36_ = lean_obj_once(&lp_phase2a_Phase2a_diam__max___closed__0, &lp_phase2a_Phase2a_diam__max___closed__0_once, _init_lp_phase2a_Phase2a_diam__max___closed__0);
return v___x_36_;
}
}
}
LEAN_EXPORT lean_object* lp_phase2a_List_foldl___at___00Phase2a_diamRat_spec__1(lean_object* v_x_37_, lean_object* v_x_38_){
_start:
{
if (lean_obj_tag(v_x_38_) == 0)
{
return v_x_37_;
}
else
{
lean_object* v_head_39_; lean_object* v_tail_40_; uint8_t v___x_41_; 
v_head_39_ = lean_ctor_get(v_x_38_, 0);
lean_inc_n(v_head_39_, 2);
v_tail_40_ = lean_ctor_get(v_x_38_, 1);
lean_inc(v_tail_40_);
lean_dec_ref_known(v_x_38_, 2);
lean_inc_ref(v_x_37_);
v___x_41_ = l_Rat_instDecidableLe(v_x_37_, v_head_39_);
if (v___x_41_ == 0)
{
lean_dec(v_head_39_);
v_x_38_ = v_tail_40_;
goto _start;
}
else
{
lean_dec_ref(v_x_37_);
v_x_37_ = v_head_39_;
v_x_38_ = v_tail_40_;
goto _start;
}
}
}
}
LEAN_EXPORT lean_object* lp_phase2a_List_foldl___at___00Phase2a_diamRat_spec__0(lean_object* v_x_44_, lean_object* v_x_45_){
_start:
{
if (lean_obj_tag(v_x_45_) == 0)
{
return v_x_44_;
}
else
{
lean_object* v_head_46_; lean_object* v_tail_47_; uint8_t v___x_48_; 
v_head_46_ = lean_ctor_get(v_x_45_, 0);
lean_inc_n(v_head_46_, 2);
v_tail_47_ = lean_ctor_get(v_x_45_, 1);
lean_inc(v_tail_47_);
lean_dec_ref_known(v_x_45_, 2);
lean_inc_ref(v_x_44_);
v___x_48_ = l_Rat_instDecidableLe(v_x_44_, v_head_46_);
if (v___x_48_ == 0)
{
lean_dec_ref(v_x_44_);
v_x_44_ = v_head_46_;
v_x_45_ = v_tail_47_;
goto _start;
}
else
{
lean_dec(v_head_46_);
v_x_45_ = v_tail_47_;
goto _start;
}
}
}
}
LEAN_EXPORT lean_object* lp_phase2a_Phase2a_diamRat(lean_object* v_phases_51_){
_start:
{
if (lean_obj_tag(v_phases_51_) == 0)
{
lean_object* v___x_52_; 
v___x_52_ = lean_obj_once(&lp_phase2a_Phase2a_absRat___closed__0, &lp_phase2a_Phase2a_absRat___closed__0_once, _init_lp_phase2a_Phase2a_absRat___closed__0);
return v___x_52_;
}
else
{
lean_object* v_head_53_; lean_object* v_tail_54_; lean_object* v_mn_55_; lean_object* v_mx_56_; lean_object* v___x_57_; 
v_head_53_ = lean_ctor_get(v_phases_51_, 0);
lean_inc_n(v_head_53_, 2);
v_tail_54_ = lean_ctor_get(v_phases_51_, 1);
lean_inc_n(v_tail_54_, 2);
lean_dec_ref_known(v_phases_51_, 2);
v_mn_55_ = lp_phase2a_List_foldl___at___00Phase2a_diamRat_spec__0(v_head_53_, v_tail_54_);
v_mx_56_ = lp_phase2a_List_foldl___at___00Phase2a_diamRat_spec__1(v_head_53_, v_tail_54_);
v___x_57_ = l_Rat_sub(v_mx_56_, v_mn_55_);
return v___x_57_;
}
}
}
static lean_object* _init_lp_phase2a_List_mapTR_loop___at___00Phase2a_couplingStep_spec__0___closed__0(void){
_start:
{
lean_object* v___x_58_; lean_object* v___x_59_; 
v___x_58_ = lean_unsigned_to_nat(2u);
v___x_59_ = l_Nat_cast___at___00Dyadic_toRat_spec__0(v___x_58_);
return v___x_59_;
}
}
static lean_object* _init_lp_phase2a_List_mapTR_loop___at___00Phase2a_couplingStep_spec__0___closed__1(void){
_start:
{
lean_object* v___x_60_; lean_object* v___x_61_; lean_object* v___x_62_; 
v___x_60_ = lean_obj_once(&lp_phase2a_List_mapTR_loop___at___00Phase2a_couplingStep_spec__0___closed__0, &lp_phase2a_List_mapTR_loop___at___00Phase2a_couplingStep_spec__0___closed__0_once, _init_lp_phase2a_List_mapTR_loop___at___00Phase2a_couplingStep_spec__0___closed__0);
v___x_61_ = lean_obj_once(&lp_phase2a_Phase2a_diam__max___closed__0, &lp_phase2a_Phase2a_diam__max___closed__0_once, _init_lp_phase2a_Phase2a_diam__max___closed__0);
v___x_62_ = l_Rat_div(v___x_61_, v___x_60_);
return v___x_62_;
}
}
LEAN_EXPORT lean_object* lp_phase2a_List_mapTR_loop___at___00Phase2a_couplingStep_spec__0(lean_object* v_meanPhase_63_, lean_object* v_a_64_, lean_object* v_a_65_){
_start:
{
if (lean_obj_tag(v_a_64_) == 0)
{
lean_object* v___x_66_; 
lean_dec_ref(v_meanPhase_63_);
v___x_66_ = l_List_reverse___redArg(v_a_65_);
return v___x_66_;
}
else
{
lean_object* v_head_67_; lean_object* v_tail_68_; lean_object* v___x_70_; uint8_t v_isShared_71_; uint8_t v_isSharedCheck_80_; 
v_head_67_ = lean_ctor_get(v_a_64_, 0);
v_tail_68_ = lean_ctor_get(v_a_64_, 1);
v_isSharedCheck_80_ = !lean_is_exclusive(v_a_64_);
if (v_isSharedCheck_80_ == 0)
{
v___x_70_ = v_a_64_;
v_isShared_71_ = v_isSharedCheck_80_;
goto v_resetjp_69_;
}
else
{
lean_inc(v_tail_68_);
lean_inc(v_head_67_);
lean_dec(v_a_64_);
v___x_70_ = lean_box(0);
v_isShared_71_ = v_isSharedCheck_80_;
goto v_resetjp_69_;
}
v_resetjp_69_:
{
lean_object* v___x_72_; lean_object* v___x_73_; lean_object* v___x_74_; lean_object* v___x_75_; lean_object* v___x_77_; 
v___x_72_ = lean_obj_once(&lp_phase2a_List_mapTR_loop___at___00Phase2a_couplingStep_spec__0___closed__1, &lp_phase2a_List_mapTR_loop___at___00Phase2a_couplingStep_spec__0___closed__1_once, _init_lp_phase2a_List_mapTR_loop___at___00Phase2a_couplingStep_spec__0___closed__1);
lean_inc(v_head_67_);
lean_inc_ref(v_meanPhase_63_);
v___x_73_ = l_Rat_sub(v_meanPhase_63_, v_head_67_);
v___x_74_ = l_Rat_mul(v___x_72_, v___x_73_);
v___x_75_ = l_Rat_add(v_head_67_, v___x_74_);
if (v_isShared_71_ == 0)
{
lean_ctor_set(v___x_70_, 1, v_a_65_);
lean_ctor_set(v___x_70_, 0, v___x_75_);
v___x_77_ = v___x_70_;
goto v_reusejp_76_;
}
else
{
lean_object* v_reuseFailAlloc_79_; 
v_reuseFailAlloc_79_ = lean_alloc_ctor(1, 2, 0);
lean_ctor_set(v_reuseFailAlloc_79_, 0, v___x_75_);
lean_ctor_set(v_reuseFailAlloc_79_, 1, v_a_65_);
v___x_77_ = v_reuseFailAlloc_79_;
goto v_reusejp_76_;
}
v_reusejp_76_:
{
v_a_64_ = v_tail_68_;
v_a_65_ = v___x_77_;
goto _start;
}
}
}
}
}
LEAN_EXPORT lean_object* lp_phase2a_Phase2a_couplingStep(lean_object* v_meanPhase_81_, lean_object* v_phases_82_){
_start:
{
lean_object* v___x_83_; lean_object* v___x_84_; 
v___x_83_ = lean_box(0);
v___x_84_ = lp_phase2a_List_mapTR_loop___at___00Phase2a_couplingStep_spec__0(v_meanPhase_81_, v_phases_82_, v___x_83_);
return v___x_84_;
}
}
LEAN_EXPORT lean_object* lp_phase2a_Phase2a_contractFactor(lean_object* v_meanPhase_85_, lean_object* v_phases_86_){
_start:
{
lean_object* v_dBefore_87_; lean_object* v___x_88_; uint8_t v___x_89_; 
lean_inc(v_phases_86_);
v_dBefore_87_ = lp_phase2a_Phase2a_diamRat(v_phases_86_);
v___x_88_ = lean_obj_once(&lp_phase2a_Phase2a_absRat___closed__0, &lp_phase2a_Phase2a_absRat___closed__0_once, _init_lp_phase2a_Phase2a_absRat___closed__0);
v___x_89_ = l_instDecidableEqRat_decEq(v_dBefore_87_, v___x_88_);
if (v___x_89_ == 0)
{
lean_object* v___x_90_; lean_object* v_dAfter_91_; lean_object* v___x_92_; 
v___x_90_ = lp_phase2a_Phase2a_couplingStep(v_meanPhase_85_, v_phases_86_);
v_dAfter_91_ = lp_phase2a_Phase2a_diamRat(v___x_90_);
v___x_92_ = l_Rat_div(v_dAfter_91_, v_dBefore_87_);
lean_dec_ref(v_dAfter_91_);
return v___x_92_;
}
else
{
lean_dec_ref(v_dBefore_87_);
lean_dec(v_phases_86_);
lean_dec_ref(v_meanPhase_85_);
return v___x_88_;
}
}
}
lean_object* initialize_Init(uint8_t builtin);
lean_object* initialize_Init(uint8_t builtin);
void lean_initialize_runtime_module();
static bool _G_initialized = false;
LEAN_EXPORT lean_object* initialize_phase2a_Phase2a_Spec(uint8_t builtin) {
lean_object * res;
if (_G_initialized) return lean_io_result_mk_ok(lean_box(0));
_G_initialized = true;
lean_initialize_runtime_module();
res = initialize_Init(builtin);
if (lean_io_result_is_error(res)) return res;
lean_dec_ref(res);
res = initialize_Init(builtin);
if (lean_io_result_is_error(res)) return res;
lean_dec_ref(res);
lp_phase2a_Phase2a_R__min = _init_lp_phase2a_Phase2a_R__min();
lean_mark_persistent(lp_phase2a_Phase2a_R__min);
lp_phase2a_Phase2a_contract__max = _init_lp_phase2a_Phase2a_contract__max();
lean_mark_persistent(lp_phase2a_Phase2a_contract__max);
lp_phase2a_Phase2a_diam__max = _init_lp_phase2a_Phase2a_diam__max();
lean_mark_persistent(lp_phase2a_Phase2a_diam__max);
return lean_io_result_mk_ok(lean_box(0));
}
#ifdef __cplusplus
}
#endif
