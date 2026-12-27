import Lean

/-! Arithmetic model for the passive optical aperture plate in PROTOCOL.md.
    All lengths are natural numbers in micrometres. -/

namespace Aperture

def volume (w h t left right bottom top : Nat) : Nat :=
  (w * h - (right - left) * (top - bottom)) * t

theorem volume_positive
    (w h t left right bottom top wallMin openingMin : Nat)
    (wallPositive : 0 < wallMin) (openingPositive : 0 < openingMin)
    (rightWall : wallMin ≤ w - right) (topWall : wallMin ≤ h - top)
    (verticalOpening : openingMin ≤ top - bottom) (thicknessPositive : 0 < t) :
    0 < volume w h t left right bottom top := by
  have apertureX : right - left < w := by omega
  have apertureY : top - bottom ≤ h := by omega
  have apertureYPositive : 0 < top - bottom := by omega
  have strict : (right - left) * (top - bottom) < w * (top - bottom) :=
    Nat.mul_lt_mul_of_pos_right apertureX apertureYPositive
  have weak : w * (top - bottom) ≤ w * h := Nat.mul_le_mul_left w apertureY
  have areaPositive : 0 < w * h - (right - left) * (top - bottom) :=
    Nat.sub_pos_of_lt (Nat.lt_of_lt_of_le strict weak)
  exact Nat.mul_pos areaPositive thicknessPositive

theorem volume_bounded
    (w h t left right bottom top cap : Nat)
    (widthBound : w ≤ cap) (heightBound : h ≤ cap) (thicknessBound : t ≤ cap) :
    volume w h t left right bottom top ≤ (cap * cap) * cap := by
  have areaBound : w * h ≤ cap * cap := Nat.mul_le_mul widthBound heightBound
  have remainingArea : w * h - (right - left) * (top - bottom) ≤ cap * cap :=
    Nat.le_trans (Nat.sub_le _ _) areaBound
  exact Nat.mul_le_mul remainingArea thicknessBound

theorem protocol_volume_fits_i64
    (w h t left right bottom top : Nat)
    (widthBound : w ≤ 100000) (heightBound : h ≤ 100000) (thicknessBound : t ≤ 100000) :
    volume w h t left right bottom top ≤ 9223372036854775807 := by
  have capBound := volume_bounded w h t left right bottom top 100000
    widthBound heightBound thicknessBound
  exact Nat.le_trans capBound (by decide)

-- Concrete acceptance witness and off-domain controls in the same model.
example : volume 60000 45000 3000 20000 40000 15000 30000 = 7200000000000 := by
  decide

example : volume 3 3 0 1 2 1 2 = 0 := by decide
example : volume 3 3 1 0 3 0 3 = 0 := by decide

-- Natural subtraction saturates. Positive volume cannot certify O1.
example : volume 3 3 1 2 1 1 2 = 9 := by decide

#print axioms volume_positive
#print axioms volume_bounded
#print axioms protocol_volume_fits_i64

end Aperture
