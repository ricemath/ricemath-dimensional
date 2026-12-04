function varargout = echelon_form(varargin)
% ECHELON_FORM Call the C echelon_form function.
% Usage: out = ricemath.dimensional.echelon_form(vars)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: numeric, text or struct; caller buffers are columns in C row order.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_dimensional_call('echelon_form', varargin{:});
end
