function out = echelon_form(varargin)
% ECHELON_FORM Call the C echelon_form function.
% Usage: out = ricemath.dimensional.echelon_form(vars)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: dimensionless real array or a struct with C field names.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dimensional_call('echelon_form', varargin{:});
end
